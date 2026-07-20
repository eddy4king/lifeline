// Shared data model lives in `lifeline-types` (single source of truth, see PRD §15 #13).
// Re-exported here so existing `crate::blood_type` / `crate::models` paths keep working.
pub use lifeline_types::blood_type;
pub use lifeline_types::models;

mod cache;
mod compliance;
mod handlers;
mod maps;
mod matching;
mod notification;
mod seed;
mod store;
#[cfg(feature = "postgres")]
mod store_pg;

use actix_web::{web, App, HttpServer};
use std::sync::Arc;
use tokio::sync::Mutex as AsyncMutex;

use crate::maps::{DistanceProvider, HaversineProvider};
use crate::notification::{MockNotifier, Notifier};

#[cfg(feature = "providers")]
use crate::maps::GoogleMapsProvider;
#[cfg(feature = "providers")]
use crate::notification::RealNotifier;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Load .env (if present) into the process environment before any config read.
    // Missing/empty values fall back to the safe demo defaults elsewhere.
    let _ = dotenvy::dotenv();

    // Notification + distance providers. Default to the mocked/demo implementations
    // so the app runs with zero configuration; set LIFELINE_PROVIDERS=real (and the
    // relevant keys) to use live per-region SMS/USSD/push and Google Maps.
    let notifier: Arc<dyn Notifier> = {
        #[cfg(feature = "providers")]
        {
            if std::env::var("LIFELINE_PROVIDERS").as_deref() == Ok("real") {
                Arc::new(RealNotifier::from_env())
            } else {
                Arc::new(MockNotifier)
            }
        }
        #[cfg(not(feature = "providers"))]
        {
            Arc::new(MockNotifier)
        }
    };
    let distance: Arc<dyn DistanceProvider> = {
        #[cfg(feature = "providers")]
        {
            if std::env::var("LIFELINE_PROVIDERS").as_deref() == Ok("real")
                && std::env::var("GOOGLE_MAPS_API_KEY").is_ok()
            {
                Arc::new(GoogleMapsProvider::from_env())
            } else {
                Arc::new(HaversineProvider)
            }
        }
        #[cfg(not(feature = "providers"))]
        {
            Arc::new(HaversineProvider)
        }
    };

    #[allow(unused_mut)]
    let mut app_state = store::AppState::new(notifier, distance);

    #[cfg(feature = "postgres")]
    {
        let url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/lifeline".to_string());
        match sqlx::postgres::PgPoolOptions::new()
            .max_connections(5)
            .connect(&url)
            .await
        {
            Ok(pool) => {
                let pg = crate::store_pg::PgStore::new(pool);
                if pg.init().await.is_ok() {
                    println!("[pg] Postgres + PostGIS store connected");
                    app_state.pg = Some(pg);
                } else {
                    eprintln!("[pg] init failed (migrations/seed): using in-memory store");
                }
            }
            Err(e) => eprintln!("[pg] connection failed ({}): using in-memory store", e),
        }
    }

    let state = web::Data::new(AsyncMutex::new(app_state));

    println!("LifeLine demo running at http://127.0.0.1:8080");
    println!("Backend (actix-web) + static web frontend. All data is simulated (Lagos).");

    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .service(web::scope("/api").configure(handlers::register_routes))
            .service(actix_files::Files::new("/", "frontend/dist").index_file("index.html"))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}

// --- HTTP integration tests -------------------------------------------------
// These exercise the full actix-web stack (routes → handlers → store → matching)
// for the safety-critical flows, so a regression in matching/compliance shows up
// end-to-end rather than only at the unit level (PRD/AGENTS.md: weight testing
// toward the matching/notification path).
#[cfg(test)]
mod integration_tests {
    use super::*;
    use actix_web::{test, web, App};
    use std::sync::Arc;
    use tokio::sync::Mutex as AsyncMutex;

    macro_rules! make_app {
        () => {
            test::init_service(
                App::new()
                    .app_data(web::Data::new(AsyncMutex::new(store::AppState::new(
                        Arc::new(MockNotifier),
                        Arc::new(HaversineProvider),
                    ))))
                    .service(web::scope("/api").configure(handlers::register_routes)),
            )
            .await
        };
    }

    /// Drive the OTP login flow and return a bearer token for `phone` as a Donor.
    async fn donor_token<S>(svc: &S, phone: &str) -> String
    where
        S: actix_web::dev::Service<
            actix_http::Request,
            Response = actix_web::dev::ServiceResponse,
            Error = actix_web::Error,
        >,
    {
        let otp: serde_json::Value = test::call_and_read_body_json(
            svc,
            test::TestRequest::post()
                .uri("/api/auth/request-otp")
                .set_json(serde_json::json!({ "phone": phone, "role": "Donor" }))
                .to_request(),
        )
        .await;
        let code = otp["otp"].as_str().unwrap().to_string();
        let login: serde_json::Value = test::call_and_read_body_json(
            svc,
            test::TestRequest::post()
                .uri("/api/auth/verify-otp")
                .set_json(serde_json::json!({ "phone": phone, "role": "Donor", "otp": code }))
                .to_request(),
        )
        .await;
        login["token"].as_str().unwrap().to_string()
    }

    async fn register_donor<S>(svc: &S, token: &str, phone: &str, bt: &str, lat: f64, lng: f64)
    where
        S: actix_web::dev::Service<
            actix_http::Request,
            Response = actix_web::dev::ServiceResponse,
            Error = actix_web::Error,
        >,
    {
        let resp = test::call_service(
            svc,
            test::TestRequest::post()
                .uri("/api/donor")
                .insert_header(("Authorization", format!("Bearer {}", token)))
                .set_json(serde_json::json!({
                    "phone": phone, "blood_type": bt,
                    "city": "Lagos", "lat": lat, "lng": lng
                }))
                .to_request(),
        )
        .await;
        assert!(resp.status().is_success(), "donor registration failed");
    }

    async fn emergency<S>(svc: &S, bt: &str, lat: f64, lng: f64) -> serde_json::Value
    where
        S: actix_web::dev::Service<
            actix_http::Request,
            Response = actix_web::dev::ServiceResponse,
            Error = actix_web::Error,
        >,
    {
        test::call_and_read_body_json(
            svc,
            test::TestRequest::post()
                .uri("/api/emergency")
                .set_json(serde_json::json!({
                    "requester_phone": "+234800000000",
                    "blood_type": bt,
                    "units": 1,
                    "hospital": "LUTH",
                    "lat": lat,
                    "lng": lng,
                    "urgency": "Critical"
                }))
                .to_request(),
        )
        .await
    }

    fn match_phones(resp: &serde_json::Value) -> Vec<String> {
        resp["matches"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m["donor"]["phone"].as_str().unwrap().to_string())
            .collect()
    }

    #[actix_web::test]
    async fn emergency_request_matches_compatible_nearby_donor_without_expanding_geofence() {
        let app = make_app!();
        let token = donor_token(&app, "+234800111111").await;
        register_donor(&app, &token, "+234800111111", "AB+", 6.5244, 3.3792).await;

        // AB+ recipient accepts only AB+ donors; our just-registered donor qualifies
        // and sits at the request location, so the geofence must NOT expand.
        let resp = emergency(&app, "AB+", 6.5244, 3.3792).await;
        assert_eq!(resp["geofence_expanded"], false);
        let phones = match_phones(&resp);
        assert!(
            phones.contains(&"+234800111111".to_string()),
            "registered AB+ donor missing from matches: {:?}",
            phones
        );
    }

    #[actix_web::test]
    async fn emergency_request_auto_expands_geofence_when_no_donor_is_nearby() {
        let app = make_app!();
        // Request at (0,0) — thousands of km from the Lagos pool. An O- recipient
        // accepts only O- donors, none of which are within 5 km, so the geofence
        // must auto-expand and re-broadcast city-wide (PRD §13.2).
        let resp = emergency(&app, "O-", 0.0, 0.0).await;
        assert_eq!(resp["geofence_expanded"], true);
        assert!(
            !resp["matches"].as_array().unwrap().is_empty(),
            "expanded geofence should still return the compatible donors"
        );
    }

    #[actix_web::test]
    async fn withdrawn_consent_skips_donor_from_matching() {
        let app = make_app!();
        let token = donor_token(&app, "+234800333333").await;
        register_donor(&app, &token, "+234800333333", "O+", 6.5244, 3.3792).await;

        let before = emergency(&app, "O+", 6.5244, 3.3792).await;
        assert!(
            match_phones(&before).contains(&"+234800333333".to_string()),
            "donor should match before consent withdrawal"
        );

        let wd: serde_json::Value = test::call_and_read_body_json(
            &app,
            test::TestRequest::post()
                .uri("/api/consent/withdraw")
                .set_json(serde_json::json!({ "phone": "+234800333333" }))
                .to_request(),
        )
        .await;
        assert_eq!(wd["consent_withdrawn"], 1);

        let after = emergency(&app, "O+", 6.5244, 3.3792).await;
        assert!(
            !match_phones(&after).contains(&"+234800333333".to_string()),
            "withdrawn donor must be skipped by matching (NDPA §32)"
        );
    }

    #[actix_web::test]
    async fn data_subject_export_and_erasure_via_http() {
        let app = make_app!();
        let token = donor_token(&app, "+234800444444").await;
        register_donor(&app, &token, "+234800444444", "O+", 6.5244, 3.3792).await;

        let export: serde_json::Value = test::call_and_read_body_json(
            &app,
            test::TestRequest::get()
                .uri("/api/me?phone=%2B234800444444")
                .to_request(),
        )
        .await;
        assert_eq!(export["donor"]["phone"], "+234800444444");

        let erased: serde_json::Value = test::call_and_read_body_json(
            &app,
            test::TestRequest::delete()
                .uri("/api/me?phone=%2B234800444444")
                .to_request(),
        )
        .await;
        assert_eq!(erased["removed_donors"], 1);

        let export2: serde_json::Value = test::call_and_read_body_json(
            &app,
            test::TestRequest::get()
                .uri("/api/me?phone=%2B234800444444")
                .to_request(),
        )
        .await;
        assert!(export2["donor"].is_null(), "donor should be gone after erasure");
    }
}
