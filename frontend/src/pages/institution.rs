use leptos::prelude::*;
use leptos::ev::SubmitEvent;
use wasm_bindgen_futures::spawn_local;

use crate::api::{api_get_json, api_post_json};
use crate::components::login::LoginBar;
use crate::dom::{alert, input_val, select_val, set_input_val};
use crate::geo::{LiveBadge, LiveLocation};
use serde_json::json;

#[component]
pub fn InstitutionPage(active: RwSignal<String>, inst_html: RwSignal<String>) -> impl IntoView {
    let class = move || if active.get() == "institution" { "screen active" } else { "screen" };

    let submit_inst = move |ev: SubmitEvent| {
        ev.prevent_default();
        spawn_local(claim_inst(inst_html));
    };
    let submit_need = move |ev: SubmitEvent| {
        ev.prevent_default();
        spawn_local(post_need());
    };
    let submit_verify = move |ev: SubmitEvent| {
        ev.prevent_default();
        spawn_local(verify_donor());
    };

    // Live location: keep the claimed bank's coordinates in sync with the device.
    let loc = LiveLocation::new();
    let started = std::rc::Rc::new(std::cell::Cell::new(false));
    Effect::new(move |_| {
        if active.get() == "institution" && !started.get() {
            started.set(true);
            loc.start();
        }
    });
    Effect::new(move |_| {
        if let Some((lat, lng)) = loc.pos.get() {
            set_input_val("in_lat", &format!("{:.4}", lat));
            set_input_val("in_lng", &format!("{:.4}", lng));
        }
    });
    let enable_loc = move |_| loc.start();

    view! {
        <section id="institution" class=class>
            <h1>"Blood bank / hospital portal"</h1>
            <LoginBar id_prefix="lg_inst" default_role="institution"/>
            <LiveBadge loc=loc/>
            <button class="big" on:click=enable_loc>"Enable live location"</button>
            <form class="card" on:submit=submit_inst>
                <label>"Name"<input id="in_name" placeholder="LUTH Blood Bank"/></label>
                <label>"License no."<input id="in_license"/></label>
                <label>"Latitude"<input id="in_lat" type="number" step="0.0001" value="6.5170"/></label>
                <label>"Longitude"<input id="in_lng" type="number" step="0.0001" value="3.3670"/></label>
                <button class="big" type="submit">"Claim your blood bank"</button>
            </form>
            <h2>"Post a need"</h2>
            <form class="card" on:submit=submit_need>
                <label>"Institution ID"<input id="nd_inst"/></label>
                <label>"Blood type"
                    <select id="nd_blood">
                        <option>"O-"</option><option>"O+"</option><option>"A-"</option><option>"A+"</option>
                        <option>"B-"</option><option>"B+"</option><option>"AB-"</option><option>"AB+"</option>
                    </select>
                </label>
                <label>"Units"<input id="nd_units" type="number" value="3"/></label>
                <label>"Hospital"<input id="nd_hospital" value="LUTH"/></label>
                <button class="big" type="submit">"Broadcast need"</button>
            </form>
            <h2>"Verify a donor"</h2>
            <form class="card" on:submit=submit_verify>
                <label>"Donor ID"<input id="vf_donor"/></label>
                <label>"Tier"
                    <select id="vf_tier">
                        <option>"PhoneVerified"</option><option>"LabVerified"</option><option>"Endorsed"</option>
                    </select>
                </label>
                <button class="big" type="submit">"Upgrade verification"</button>
            </form>
            <h2>"Institutions"</h2>
            <div class="grid" inner_html=move || inst_html.get()></div>
        </section>
    }
}

pub async fn claim_inst(html: RwSignal<String>) {
    let body = json!({
        "name": input_val("in_name"),
        "license_number": input_val("in_license"),
        "lat": input_val("in_lat").parse::<f64>().unwrap_or(6.5170),
        "lng": input_val("in_lng").parse::<f64>().unwrap_or(3.3670),
    })
    .to_string();
    if let Some(v) = api_post_json("/institution", &body).await {
        if let Some(id) = v["id"].as_str() {
            set_input_val("nd_inst", id);
        }
    }
    load_institutions(html).await;
}

pub async fn post_need() {
    let inst = input_val("nd_inst");
    let body = json!({
        "blood_type": select_val("nd_blood"),
        "units": input_val("nd_units").parse::<u32>().unwrap_or(3),
        "hospital": input_val("nd_hospital"),
        "lat": 6.5244,
        "lng": 3.3792,
        "urgency": "Urgent",
    })
    .to_string();
    if let Some(v) = api_post_json(&format!("/institution/{}/need", inst), &body).await {
        let rid = v["request_id"].as_str().unwrap_or("");
        let notified = v["notified"].as_u64().unwrap_or(0);
        alert(&format!("Need broadcast. Request ID: {} · notified {}", rid, notified));
    } else {
        alert("Failed to broadcast need.");
    }
}

pub async fn verify_donor() {
    let body = json!({
        "donor_id": input_val("vf_donor"),
        "tier": select_val("vf_tier"),
    })
    .to_string();
    api_post_json("/donor/verify", &body).await;
    alert("Donor verification updated.");
}

pub async fn load_institutions(html: RwSignal<String>) {
    if let Some(v) = api_get_json("/institutions").await {
        if let Some(arr) = v.as_array() {
            let mut s = String::new();
            for i in arr {
                let name = i["name"].as_str().unwrap_or("");
                let lic = i["license_number"].as_str().unwrap_or("");
                let verified = i["verified"].as_bool().unwrap_or(false);
                let mark = if verified { "✅" } else { "⏳ unverified" };
                s.push_str(&format!(
                    "<div class=\"tile\"><div><strong>{}</strong> {}</div><div class=\"muted\">License {}</div></div>",
                    name, mark, lic
                ));
            }
            html.set(s);
        }
    }
}
