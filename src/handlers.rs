use crate::blood_type::BloodType;
use crate::models::{
    Availability, Consent, ConsentScope, Donor, HealthId, Institution, RequestStatus,
    VerificationTier, BloodRequest, new_id, Role,
};
use crate::store::AppState;
use actix_web::{web, HttpRequest, HttpResponse, Responder};
use chrono::Utc;
use serde::Deserialize;
use tokio::sync::Mutex;

#[derive(Deserialize)]
pub struct EmergencyReq {
    pub requester_phone: String,
    pub blood_type: String,
    pub units: u32,
    pub hospital: String,
    pub lat: f64,
    pub lng: f64,
    pub urgency: Option<String>,
}

#[derive(Deserialize)]
pub struct DonorReg {
    pub phone: String,
    pub blood_type: String,
    pub city: String,
    pub lat: f64,
    pub lng: f64,
}

#[derive(Deserialize)]
pub struct InstitutionReg {
    pub name: String,
    pub license_number: String,
    pub lat: f64,
    pub lng: f64,
}

#[derive(Deserialize)]
pub struct NeedReq {
    pub blood_type: String,
    pub units: u32,
    pub hospital: String,
    pub lat: f64,
    pub lng: f64,
    pub urgency: Option<String>,
}

#[derive(Deserialize)]
pub struct VerifyReq {
    pub donor_id: String,
    pub tier: String,
}

#[derive(Deserialize)]
pub struct HealthIdReq {
    pub subscriber_phone: String,
    pub blood_type: String,
    pub allergies: Option<Vec<String>>,
    pub conditions: Option<Vec<String>>,
    pub medications: Option<Vec<String>>,
    pub emergency_contact: String,
    pub organ_donor: Option<bool>,
}

#[derive(Deserialize)]
pub struct RespondReq {
    pub request_id: String,
    pub donor_id: String,
    pub accepted: bool,
}

fn parse_bt(s: &str) -> Result<BloodType, HttpResponse> {
    BloodType::from_str(s).ok_or_else(|| HttpResponse::BadRequest().body("invalid blood type"))
}

fn parse_urgency(s: Option<String>) -> crate::models::Urgency {
    match s.as_deref() {
        Some("Critical") => crate::models::Urgency::Critical,
        Some("Standard") => crate::models::Urgency::Standard,
        _ => crate::models::Urgency::Urgent,
    }
}

fn tier_from_str(s: &str) -> VerificationTier {
    match s {
        "PhoneVerified" => VerificationTier::PhoneVerified,
        "LabVerified" => VerificationTier::LabVerified,
        "Endorsed" => VerificationTier::Endorsed,
        _ => VerificationTier::Unverified,
    }
}

pub async fn create_emergency(
    data: web::Data<Mutex<AppState>>,
    body: web::Json<EmergencyReq>,
) -> impl Responder {
    let bt = match parse_bt(&body.blood_type) {
        Ok(b) => b,
        Err(e) => return e,
    };
    let urgency = parse_urgency(body.urgency.clone());
    let mut state = data.lock().await;
    let req = BloodRequest {
        id: new_id(),
        requester_phone: body.requester_phone.clone(),
        blood_type: bt,
        units: body.units,
        hospital: body.hospital.clone(),
        lat: body.lat,
        lng: body.lng,
        urgency,
        status: RequestStatus::Open,
        created_at: Utc::now(),
        notified_donor_ids: Vec::new(),
        geofence_km: 5.0,
    };
    let rid = req.id.clone();
    let (matches, expanded, notified) = state.create_request(req).await;
    HttpResponse::Ok().json(serde_json::json!({
        "request_id": rid,
        "notified": notified,
        "geofence_expanded": expanded,
        "matches": matches,
    }))
}

pub async fn get_request(
    data: web::Data<Mutex<AppState>>,
    path: web::Path<String>,
) -> impl Responder {
    let rid = path.into_inner();
    let state = data.lock().await;
    match state.get_request(&rid).await {
        Some((req, matches, expanded)) => HttpResponse::Ok().json(serde_json::json!({
            "request": req,
            "geofence_expanded": expanded,
            "matches": matches,
        })),
        None => HttpResponse::NotFound().body("request not found"),
    }
}

pub async fn register_donor(
    data: web::Data<Mutex<AppState>>,
    req: HttpRequest,
    body: web::Json<DonorReg>,
) -> impl Responder {
    let bt = match parse_bt(&body.blood_type) {
        Ok(b) => b,
        Err(e) => return e,
    };
    let mut state = data.lock().await;
    let phone = match auth_phone(&req, &*state, Role::Donor) {
        Ok(p) => p,
        Err(resp) => return resp,
    };
    let donor = Donor {
        id: new_id(),
        phone,
        blood_type: bt,
        city: body.city.clone(),
        lat: body.lat,
        lng: body.lng,
        verification: VerificationTier::Unverified,
        availability: Availability::EligibleNow,
        eligible_from: None,
        ranking_score: 0.0,
        donation_count: 0,
        consent: Consent::granted(vec![ConsentScope::Matching]),
    };
    state.add_donor(donor.clone()).await;
    HttpResponse::Ok().json(donor)
}

pub async fn list_donors(data: web::Data<Mutex<AppState>>) -> impl Responder {
    let state = data.lock().await;
    let donors = state.donors().await;
    HttpResponse::Ok().json(donors)
}

pub async fn claim_institution(
    data: web::Data<Mutex<AppState>>,
    body: web::Json<InstitutionReg>,
) -> impl Responder {
    let mut state = data.lock().await;
    let inst = Institution {
        id: new_id(),
        name: body.name.clone(),
        license_number: body.license_number.clone(),
        lat: body.lat,
        lng: body.lng,
        verified: false,
        ranking_score: 0.0,
        consent: Consent::granted(vec![ConsentScope::Matching]),
    };
    state.institutions.push(inst.clone());
    HttpResponse::Ok().json(inst)
}

pub async fn list_institutions(data: web::Data<Mutex<AppState>>) -> impl Responder {
    let state = data.lock().await;
    let institutions = state.institutions().await;
    HttpResponse::Ok().json(institutions)
}

pub async fn post_need(
    data: web::Data<Mutex<AppState>>,
    req: HttpRequest,
    path: web::Path<String>,
    body: web::Json<NeedReq>,
) -> impl Responder {
    let bt = match parse_bt(&body.blood_type) {
        Ok(b) => b,
        Err(e) => return e,
    };
    let inst_id = path.into_inner();
    let urgency = parse_urgency(body.urgency.clone());
    let mut state = data.lock().await;
    if let Err(resp) = auth_phone(&req, &*state, Role::Institution) {
        return resp;
    }
    if state.find_institution(&inst_id).is_none() {
        return HttpResponse::NotFound().body("institution not found");
    }
    let req = BloodRequest {
        id: new_id(),
        requester_phone: inst_id.clone(),
        blood_type: bt,
        units: body.units,
        hospital: body.hospital.clone(),
        lat: body.lat,
        lng: body.lng,
        urgency,
        status: RequestStatus::Open,
        created_at: Utc::now(),
        notified_donor_ids: Vec::new(),
        geofence_km: 5.0,
    };
    let rid = req.id.clone();
    let (matches, expanded, notified) = state.create_request(req).await;
    HttpResponse::Ok().json(serde_json::json!({
        "institution_id": inst_id,
        "request_id": rid,
        "notified": notified,
        "geofence_expanded": expanded,
        "matches": matches,
    }))
}

pub async fn verify_donor(
    data: web::Data<Mutex<AppState>>,
    req: HttpRequest,
    body: web::Json<VerifyReq>,
) -> impl Responder {
    let tier = tier_from_str(&body.tier);
    let mut state = data.lock().await;
    if let Err(resp) = auth_phone(&req, &*state, Role::Institution) {
        return resp;
    }
    match state.set_verify(&body.donor_id, tier).await {
        Some(d) => HttpResponse::Ok().json(d),
        None => HttpResponse::NotFound().body("donor not found"),
    }
}

pub async fn create_health_id(
    data: web::Data<Mutex<AppState>>,
    req: HttpRequest,
    body: web::Json<HealthIdReq>,
) -> impl Responder {
    let bt = match parse_bt(&body.blood_type) {
        Ok(b) => b,
        Err(e) => return e,
    };
    let mut state = data.lock().await;
    let phone = match auth_phone(&req, &*state, Role::Requester) {
        Ok(p) => p,
        Err(resp) => return resp,
    };
    let hid = HealthId {
        id: new_id(),
        subscriber_phone: phone,
        blood_type: bt,
        allergies: body.allergies.clone().unwrap_or_default(),
        conditions: body.conditions.clone().unwrap_or_default(),
        medications: body.medications.clone().unwrap_or_default(),
        emergency_contact: body.emergency_contact.clone(),
        organ_donor: body.organ_donor.unwrap_or(false),
        encrypted: true,
        consent: Consent::granted(vec![ConsentScope::HealthId]),
    };
    state.create_health(hid.clone()).await;
    HttpResponse::Ok().json(hid)
}

pub async fn get_health_id(
    data: web::Data<Mutex<AppState>>,
    path: web::Path<String>,
    query: web::Query<std::collections::HashMap<String, String>>,
) -> impl Responder {
    let mut state = data.lock().await;
    let phone = path.into_inner();
    let accessor = query
        .get("accessor")
        .cloned()
        .unwrap_or_else(|| "system".to_string());
    let reason = query
        .get("reason")
        .cloned()
        .unwrap_or_else(|| "lookup".to_string());
    let full = query.get("full").map(|v| v == "true").unwrap_or(false);
    let hid = match state.health(&phone).await {
        Some(h) => h,
        None => {
            state.record_health_access(&phone, &accessor, &reason, false, "denied");
            return HttpResponse::NotFound().body("no health id");
        }
    };
    // Fully access-logged health-ID store (PRD constraints).
    state.record_health_access(&phone, &accessor, &reason, full, "granted");
    if full {
        HttpResponse::Ok().json(hid)
    } else {
        HttpResponse::Ok().json(serde_json::json!({
            "blood_type": hid.blood_type.to_string(),
            "emergency_contact": hid.emergency_contact,
        }))
    }
}

pub async fn respond_request(
    data: web::Data<Mutex<AppState>>,
    body: web::Json<RespondReq>,
) -> impl Responder {
    let mut state = data.lock().await;
    match state.respond(&body.request_id, &body.donor_id, body.accepted).await {
        Some(req) => HttpResponse::Ok().json(req),
        None => HttpResponse::NotFound().body("request not found"),
    }
}

// --- NDPA/NDPC compliance endpoints (PRD §15) ---------------------------------

#[derive(Deserialize)]
pub struct WithdrawConsentReq {
    pub phone: String,
}

#[derive(Deserialize)]
pub struct RectifyReq {
    pub phone: String,
    pub city: Option<String>,
    pub lat: Option<f64>,
    pub lng: Option<f64>,
    pub allergies: Option<Vec<String>>,
    pub conditions: Option<Vec<String>>,
    pub medications: Option<Vec<String>>,
    pub emergency_contact: Option<String>,
}

#[derive(Deserialize)]
pub struct OtpRequest {
    pub phone: String,
    pub role: String,
}

#[derive(Deserialize)]
pub struct OtpVerify {
    pub phone: String,
    pub role: String,
    pub otp: String,
}

#[derive(Deserialize)]
pub struct LogoutReq {
    pub token: String,
}

/// Extract a bearer token from the `Authorization` header or `?token=` query.
fn bearer(req: &HttpRequest) -> Option<String> {
    if let Some(h) = req.headers().get("Authorization") {
        if let Ok(s) = h.to_str() {
            if let Some(t) = s.strip_prefix("Bearer ") {
                return Some(t.to_string());
            }
        }
    }
    if let Some(q) = req.query_string().strip_prefix("token=") {
        return Some(q.to_string());
    }
    None
}

/// Authenticate the request for `role`. Returns the verified session phone, or
/// an error response. The protected handler should `return` the error directly.
fn auth_phone(req: &HttpRequest, data: &AppState, role: Role) -> Result<String, HttpResponse> {
    let token = bearer(req).ok_or_else(|| HttpResponse::Unauthorized().body("login required"))?;
    let sess = data
        .session(&token)
        .ok_or_else(|| HttpResponse::Unauthorized().body("invalid or expired session"))?;
    if sess.role != role {
        return Err(HttpResponse::Forbidden().body("account role not permitted"));
    }
    Ok(sess.phone)
}

/// `POST /api/auth/request-otp` — issue a 6-digit OTP for `phone`+`role`.
/// Demo returns the code in the response (`dev: true`) so login is one tap.
pub async fn auth_request_otp(
    data: web::Data<Mutex<AppState>>,
    body: web::Json<OtpRequest>,
) -> impl Responder {
    let role = Role::from_str(&body.role);
    let code = data.lock().await.request_otp(&body.phone, role);
    HttpResponse::Ok().json(serde_json::json!({ "otp": code, "dev": true }))
}

/// `POST /api/auth/verify-otp` — verify and mint a session token.
pub async fn auth_verify_otp(
    data: web::Data<Mutex<AppState>>,
    body: web::Json<OtpVerify>,
) -> impl Responder {
    let role = Role::from_str(&body.role);
    let token = data.lock().await.verify_otp(&body.phone, role, &body.otp);
    match token {
        Some(t) => HttpResponse::Ok().json(serde_json::json!({ "token": t, "role": role.as_str() })),
        None => HttpResponse::Unauthorized().body("invalid or expired OTP"),
    }
}

/// `GET /api/auth/session?token=` — inspect the current session.
pub async fn auth_session(
    data: web::Data<Mutex<AppState>>,
    req: HttpRequest,
) -> impl Responder {
    let token = match bearer(&req) {
        Some(t) => t,
        None => return HttpResponse::Unauthorized().body("login required"),
    };
    match data.lock().await.session(&token) {
        Some(s) => HttpResponse::Ok().json(s),
        None => HttpResponse::Unauthorized().body("invalid or expired session"),
    }
}

/// `POST /api/auth/logout` — invalidate the session.
pub async fn auth_logout(
    data: web::Data<Mutex<AppState>>,
    body: web::Json<LogoutReq>,
) -> impl Responder {
    data.lock().await.logout(&body.token);
    HttpResponse::Ok().json(serde_json::json!({ "logged_out": true }))
}

/// `GET /api/privacy` — current privacy notice (NDPA transparency, §2.2).
pub async fn privacy_notice() -> impl Responder {
    HttpResponse::Ok().json(crate::compliance::privacy_notice())
}

/// `GET /api/me?phone=...` — data-subject access & portability (NDPA §34).
pub async fn data_export(
    data: web::Data<Mutex<AppState>>,
    query: web::Query<std::collections::HashMap<String, String>>,
) -> impl Responder {
    let phone = match query.get("phone") {
        Some(p) if !p.is_empty() => p.clone(),
        _ => return HttpResponse::BadRequest().body("phone required"),
    };
    let state = data.lock().await;
    HttpResponse::Ok().json(state.data_export(&phone).await)
}

/// `DELETE /api/me?phone=...` — erasure / right to be forgotten (NDPA §35).
pub async fn data_erasure(
    data: web::Data<Mutex<AppState>>,
    query: web::Query<std::collections::HashMap<String, String>>,
) -> impl Responder {
    let phone = match query.get("phone") {
        Some(p) if !p.is_empty() => p.clone(),
        _ => return HttpResponse::BadRequest().body("phone required"),
    };
    let mut state = data.lock().await;
    let result = state.data_erasure(&phone).await;
    let removed = result.removed_donors + result.removed_requesters + result.removed_health_ids;
    if removed == 0 && result.anonymized_requests == 0 {
        return HttpResponse::NotFound().json(result);
    }
    HttpResponse::Ok().json(result)
}

/// `PUT /api/me` — rectification of the subject's own profile (NDPA §33).
pub async fn data_rectify(
    data: web::Data<Mutex<AppState>>,
    body: web::Json<RectifyReq>,
) -> impl Responder {
    if body.phone.is_empty() {
        return HttpResponse::BadRequest().body("phone required");
    }
    let mut state = data.lock().await;
    let changed = state
        .data_rectify(
            &body.phone,
            body.city.clone(),
            body.lat,
            body.lng,
            body.allergies.clone(),
            body.conditions.clone(),
            body.medications.clone(),
            body.emergency_contact.clone(),
        )
        .await;
    if changed {
        HttpResponse::Ok().json(serde_json::json!({ "rectified": true }))
    } else {
        HttpResponse::NotFound().body("no record for phone")
    }
}

/// `POST /api/consent/withdraw` — withdraw consent at any time (NDPA §32).
pub async fn withdraw_consent(
    data: web::Data<Mutex<AppState>>,
    body: web::Json<WithdrawConsentReq>,
) -> impl Responder {
    if body.phone.is_empty() {
        return HttpResponse::BadRequest().body("phone required");
    }
    let mut state = data.lock().await;
    let records = state.withdraw_consent(&body.phone).await;
    HttpResponse::Ok().json(serde_json::json!({ "consent_withdrawn": records }))
}

/// `GET /api/healthid/{phone}/audit` — health-ID access log (PRD constraints).
pub async fn health_audit(
    data: web::Data<Mutex<AppState>>,
    path: web::Path<String>,
) -> impl Responder {
    let phone = path.into_inner();
    let state = data.lock().await;
    HttpResponse::Ok().json(state.health_audit(&phone))
}

/// `POST /api/admin/sweep` — retention sweep: anonymize expired request PII.
pub async fn sweep(
    data: web::Data<Mutex<AppState>>,
) -> impl Responder {
    let mut state = data.lock().await;
    let n = state.sweep_expired().await;
    HttpResponse::Ok().json(serde_json::json!({ "anonymized_requests": n }))
}

/// Register every `/api` route. Shared by `main` (runtime server) and the
/// `#[cfg(test)]` integration harness so the tests exercise the exact same
/// surface the running server exposes — no duplicated route tables.
pub fn register_routes(cfg: &mut web::ServiceConfig) {
    cfg.route("/emergency", web::post().to(create_emergency))
        .route("/request/{id}", web::get().to(get_request))
        .route("/request/respond", web::post().to(respond_request))
        .route("/donor", web::post().to(register_donor))
        .route("/donors", web::get().to(list_donors))
        .route("/institution", web::post().to(claim_institution))
        .route("/institutions", web::get().to(list_institutions))
        .route("/institution/{id}/need", web::post().to(post_need))
        .route("/donor/verify", web::post().to(verify_donor))
        .route("/healthid", web::post().to(create_health_id))
        .route("/healthid/{phone}", web::get().to(get_health_id))
        .route("/healthid/{phone}/audit", web::get().to(health_audit))
        .route("/privacy", web::get().to(privacy_notice))
        .route("/me", web::get().to(data_export))
        .route("/me", web::delete().to(data_erasure))
        .route("/me", web::put().to(data_rectify))
        .route("/consent/withdraw", web::post().to(withdraw_consent))
        .route("/admin/sweep", web::post().to(sweep))
        .route("/auth/request-otp", web::post().to(auth_request_otp))
        .route("/auth/verify-otp", web::post().to(auth_verify_otp))
        .route("/auth/session", web::get().to(auth_session))
        .route("/auth/logout", web::post().to(auth_logout));
}
