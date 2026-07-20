use leptos::prelude::*;
use leptos::ev::SubmitEvent;
use wasm_bindgen_futures::spawn_local;

use crate::api::{api_get_json, api_post_json};
use crate::dom::{input_val, select_val};
use crate::geo::{LiveBadge, LiveLocation};
use crate::map::{plot_live, plot_request};
use crate::ui::{badge, fmt};
use serde_json::json;

#[component]
pub fn EmergencyPage(
    active: RwSignal<String>,
    emergency_html: RwSignal<String>,
    last_request_id: RwSignal<String>,
    ambulance_sent: RwSignal<bool>,
) -> impl IntoView {
    let class = move || if active.get() == "emergency" { "screen active" } else { "screen" };

    // Request coordinates, defaulting to central Lagos until a live fix arrives.
    let req_lat = RwSignal::new(6.5244);
    let req_lng = RwSignal::new(3.3792);

    let submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        spawn_local(submit_emergency(emergency_html, last_request_id, ambulance_sent, req_lat, req_lng));
    };
    let check_live = move |_| {
        let id = last_request_id.get();
        if !id.is_empty() {
            spawn_local(show_live(id, emergency_html));
        }
    };

    // Live location: the receiver's position drives the request coordinates
    // and the "you are here" marker on the map.
    let loc = LiveLocation::new();
    let started = std::rc::Rc::new(std::cell::Cell::new(false));
    Effect::new(move |_| {
        if active.get() == "emergency" && !started.get() {
            started.set(true);
            loc.start();
        }
    });
    Effect::new(move |_| {
        if let Some((lat, lng)) = loc.pos.get() {
            req_lat.set(lat);
            req_lng.set(lng);
            plot_live(lat, lng);
        }
    });
    let enable_loc = move |_| loc.start();

    view! {
        <section id="emergency" class=class>
            <h1 class="alert">"Request urgent blood"</h1>
            <p class="sub">"No account needed. 3 taps, under 30 seconds."</p>
            <LiveBadge loc=loc/>
            <button class="big" on:click=enable_loc>"Enable live location"</button>
            <form class="card" on:submit=submit>
                <label>"Phone"<input id="em_phone" placeholder="+23480..."/></label>
                <label>"Blood type"
                    <select id="em_blood">
                        <option>"O-"</option><option>"O+"</option><option>"A-"</option><option>"A+"</option>
                        <option>"B-"</option><option>"B+"</option><option>"AB-"</option><option>"AB+"</option>
                    </select>
                </label>
                <label>"Units"<input id="em_units" type="number" min="1" value="2"/></label>
                <label>"Hospital"<input id="em_hospital" placeholder="LUTH, Idi-Araba"/></label>
                <label>"Urgency"
                    <select id="em_urgency">
                        <option>"Urgent"</option><option>"Critical"</option><option>"Standard"</option>
                    </select>
                </label>
                <button class="big red" type="submit">"Send emergency request"</button>
            </form>
            <div id="emergencyResult" inner_html=move || emergency_html.get()></div>
            <crate::map::MapView/>
            <button class="big" on:click=check_live>"View live status"</button>
        </section>
    }
}

pub async fn submit_emergency(
    html: RwSignal<String>,
    last: RwSignal<String>,
    sent: RwSignal<bool>,
    req_lat: RwSignal<f64>,
    req_lng: RwSignal<f64>,
) {
    let lat = req_lat.get();
    let lng = req_lng.get();
    let body = json!({
        "requester_phone": input_val("em_phone"),
        "blood_type": select_val("em_blood"),
        "units": input_val("em_units").parse::<u32>().unwrap_or(2),
        "hospital": input_val("em_hospital"),
        "lat": lat,
        "lng": lng,
        "urgency": select_val("em_urgency"),
    })
    .to_string();
    if let Some(v) = api_post_json("/emergency", &body).await {
        let rid = v["request_id"].as_str().unwrap_or("").to_string();
        last.set(rid.clone());
        sent.set(true);
        plot_request(lat, lng, &select_val("em_blood"), &input_val("em_hospital"));
        let notified = v["notified"].as_u64().unwrap_or(0);
        let expanded = v["geofence_expanded"].as_bool().unwrap_or(false);
        let warn = if expanded {
            "<p class=\"warn\">No donor in 5 km — geofence auto-expanded citywide.</p>"
        } else {
            ""
        };
        let mut matches_html = String::new();
        if let Some(arr) = v["matches"].as_array() {
            for m in arr {
                let d = &m["donor"];
                let bt = d["blood_type"].as_str().unwrap_or("");
                let dist = m["distance_km"].as_f64().unwrap_or(0.0);
                let tier = d["verification"].as_str().unwrap_or("");
                let score = d["ranking_score"].as_f64().unwrap_or(0.0);
                matches_html.push_str(&format!(
                    "<div class=\"match\"><strong>{}</strong> · {} km {} <span class=\"score\">rank {}</span></div>",
                    bt, fmt(dist), badge(tier), fmt(score)
                ));
            }
        }
        html.set(format!(
            "<div class=\"card result\"><h3>Request sent</h3><p>Notified <b>{}</b> donor(s). Request ID: <code>{}</code></p>{}<div class=\"matches\">{}</div></div>",
            notified, rid, warn, matches_html
        ));
    } else {
        html.set("<div class=\"card result\">Request failed.</div>".to_string());
    }
}

pub async fn show_live(id: String, html: RwSignal<String>) {
    if let Some(v) = api_get_json(&format!("/request/{}", id)).await {
        let req = &v["request"];
        let arr = req["notified_donor_ids"].as_array();
        let notified = arr.map(|a| a.len()).unwrap_or(0);
        let accepted = arr
            .map(|a| a.iter().filter(|x| x[1].as_bool() == Some(true)).count())
            .unwrap_or(0);
        let status = req["status"].as_str().unwrap_or("");
        let extra = format!(
            "<div class=\"card result\"><p><b>Live:</b> {} notified, {} accepted. Status: {}</p></div>",
            notified, accepted, status
        );
        let cur = html.get();
        html.set(format!("{}{}", cur, extra));
    }
}
