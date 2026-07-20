use leptos::prelude::*;
use leptos::ev::SubmitEvent;
use wasm_bindgen_futures::spawn_local;

use crate::api::{api_get_json, api_post_json};
use crate::components::login::LoginBar;
use crate::dom::{input_val, select_val, set_input_val};
use crate::geo::{LiveBadge, LiveLocation};
use crate::ui::{badge, fmt};
use serde_json::json;

/// Great-circle distance (km) between two lat/lng points.
fn haversine(lat1: f64, lng1: f64, lat2: f64, lng2: f64) -> f64 {
    let r = 6371.0;
    let dlat = (lat2 - lat1).to_radians();
    let dlng = (lng2 - lng1).to_radians();
    let a = (dlat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (dlng / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().asin();
    r * c
}

#[component]
pub fn DonorPage(active: RwSignal<String>, donor_html: RwSignal<String>) -> impl IntoView {
    let class = move || if active.get() == "donor" { "screen active" } else { "screen" };

    let submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        spawn_local(register_donor(donor_html));
    };

    // Live location: watch the device GPS while on the donor screen and keep
    // the form + nearest-bank lookup in sync with it.
    let loc = LiveLocation::new();
    let started = std::rc::Rc::new(std::cell::Cell::new(false));
    Effect::new(move |_| {
        if active.get() == "donor" && !started.get() {
            started.set(true);
            loc.start();
        }
    });

    // Nearest blood bank to this donor's location (refreshed on screen entry).
    let nearest_html = RwSignal::new(String::new());
    Effect::new(move |_| {
        if active.get() == "donor" {
            let lat = input_val("dn_lat").parse::<f64>().unwrap_or(6.5244);
            let lng = input_val("dn_lng").parse::<f64>().unwrap_or(3.3792);
            spawn_local(load_nearest_bank(lat, lng, nearest_html));
        }
    });
    // When a live fix arrives, write it into the form and recompute nearest.
    Effect::new(move |_| {
        if let Some((lat, lng)) = loc.pos.get() {
            set_input_val("dn_lat", &format!("{:.4}", lat));
            set_input_val("dn_lng", &format!("{:.4}", lng));
            if active.get() == "donor" {
                spawn_local(load_nearest_bank(lat, lng, nearest_html));
            }
        }
    });
    let find_nearest = move |_| {
        let lat = input_val("dn_lat").parse::<f64>().unwrap_or(6.5244);
        let lng = input_val("dn_lng").parse::<f64>().unwrap_or(3.3792);
        spawn_local(load_nearest_bank(lat, lng, nearest_html));
    };
    let enable_loc = move |_| loc.start();

    view! {
        <section id="donor" class=class>
            <h1>"Become a donor"</h1>
            <LoginBar id_prefix="lg_donor" default_role="donor"/>
            <LiveBadge loc=loc/>
            <button class="big" on:click=enable_loc>"Enable live location"</button>
            <form class="card" on:submit=submit>
                <label>"Phone"<input id="dn_phone" placeholder="+23480..."/></label>
                <label>"Blood type"
                    <select id="dn_blood">
                        <option>"O-"</option><option>"O+"</option><option>"A-"</option><option>"A+"</option>
                        <option>"B-"</option><option>"B+"</option><option>"AB-"</option><option>"AB+"</option>
                    </select>
                </label>
                <label>"City"<input id="dn_city" value="Lagos"/></label>
                <label>"Latitude"<input id="dn_lat" type="number" step="0.0001" value="6.5244"/></label>
                <label>"Longitude"<input id="dn_lng" type="number" step="0.0001" value="3.3792"/></label>
                <button class="big" type="submit">"Join the matchable pool"</button>
            </form>

            <h2>"Nearest blood bank to donate"</h2>
            <div id="nearestBank" inner_html=move || nearest_html.get()></div>
            <button class="big" on:click=find_nearest>"Find nearest blood bank"</button>

            <h2>"Registered donors"</h2>
            <div class="grid" inner_html=move || donor_html.get()></div>
        </section>
    }
}

pub async fn register_donor(html: RwSignal<String>) {
    let body = json!({
        "phone": input_val("dn_phone"),
        "blood_type": select_val("dn_blood"),
        "city": input_val("dn_city"),
        "lat": input_val("dn_lat").parse::<f64>().unwrap_or(6.5244),
        "lng": input_val("dn_lng").parse::<f64>().unwrap_or(3.3792),
    })
    .to_string();
    api_post_json("/donor", &body).await;
    load_donors(html).await;
}

pub async fn load_donors(html: RwSignal<String>) {
    if let Some(v) = api_get_json("/donors").await {
        if let Some(arr) = v.as_array() {
            let mut s = String::new();
            for d in arr {
                let bt = d["blood_type"].as_str().unwrap_or("");
                let tier = d["verification"].as_str().unwrap_or("");
                let city = d["city"].as_str().unwrap_or("");
                let score = d["ranking_score"].as_f64().unwrap_or(0.0);
                let avail = d["availability"].as_str().unwrap_or("");
                let phone = d["phone"].as_str().unwrap_or("");
                s.push_str(&format!(
                    "<div class=\"tile\"><div><strong>{}</strong> {}</div><div class=\"muted\">{} · rank {} · {}</div><div class=\"muted\">{}</div></div>",
                    bt, badge(tier), city, fmt(score), avail, phone
                ));
            }
            html.set(s);
        }
    }
}

/// Fetch all blood banks and surface the one closest to the donor, with its
/// distance and verification status (verified/unverified badges keep the
/// self-reported vs confirmed distinction legible, per PRD).
pub async fn load_nearest_bank(lat: f64, lng: f64, html: RwSignal<String>) {
    match api_get_json("/institutions").await {
        Some(v) => {
            let mut best: Option<(f64, &serde_json::Value)> = None;
            if let Some(arr) = v.as_array() {
                for inst in arr {
                    let ilat = inst["lat"].as_f64().unwrap_or(f64::NAN);
                    let ilng = inst["lng"].as_f64().unwrap_or(f64::NAN);
                    if ilat.is_nan() || ilng.is_nan() {
                        continue;
                    }
                    let d = haversine(lat, lng, ilat, ilng);
                    best = match best {
                        None => Some((d, inst)),
                        Some((bd, _)) if d < bd => Some((d, inst)),
                        other => other,
                    };
                }
            }
            match best {
                Some((d, inst)) => {
                    let name = inst["name"].as_str().unwrap_or("");
                    let lic = inst["license_number"].as_str().unwrap_or("");
                    let verified = inst["verified"].as_bool().unwrap_or(false);
                    let mark = if verified {
                        "<span class=\"badge verified\">verified</span>"
                    } else {
                        "<span class=\"badge self\">unverified</span>"
                    };
                    html.set(format!(
                        "<div class=\"card result\"><h3>Nearest blood bank</h3>\
                         <p><strong>{}</strong> {}</p>\
                         <p class=\"muted\">License {} · {:.2} km away</p></div>",
                        name, mark, lic, d
                    ));
                }
                None => html.set(
                    "<div class=\"card result\">No blood banks yet — claim one from the blood-bank portal.</div>"
                        .to_string(),
                ),
            }
        }
        None => html.set("<div class=\"card result\">Could not load blood banks.</div>".to_string()),
    }
}
