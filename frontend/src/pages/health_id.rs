use leptos::prelude::*;
use leptos::ev::SubmitEvent;
use wasm_bindgen_futures::spawn_local;

use crate::api::{api_get_json, api_post_json};
use crate::components::login::LoginBar;
use crate::dom::{checked_val, input_val, select_val};
use crate::ui::escape_html;
use serde_json::json;

#[component]
pub fn HealthIdPage(active: RwSignal<String>, health_html: RwSignal<String>) -> impl IntoView {
    let class = move || if active.get() == "healthid" { "screen active" } else { "screen" };

    let submit_health = move |ev: SubmitEvent| {
        ev.prevent_default();
        spawn_local(create_health(health_html));
    };
    let submit_lookup = move |ev: SubmitEvent| {
        ev.prevent_default();
        spawn_local(lookup_health(health_html));
    };

    view! {
        <section id="healthid" class=class>
            <h1>"Emergency Health ID"</h1>
            <LoginBar id_prefix="lg_health" default_role="requester"/>
            <form class="card" on:submit=submit_health>
                <label>"Subscriber phone"<input id="hd_phone" placeholder="+23480..."/></label>
                <label>"Blood type"
                    <select id="hd_blood">
                        <option>"O-"</option><option>"O+"</option><option>"A-"</option><option>"A+"</option>
                        <option>"B-"</option><option>"B+"</option><option>"AB-"</option><option>"AB+"</option>
                    </select>
                </label>
                <label>"Allergies"<input id="hd_allergies" placeholder="Penicillin"/></label>
                <label>"Conditions"<input id="hd_conditions" placeholder="Asthma"/></label>
                <label>"Medications"<input id="hd_meds" placeholder="Ventolin"/></label>
                <label>"Emergency contact"<input id="hd_contact" placeholder="+23481..."/></label>
                <label>"Organ donor"<input id="hd_organ" type="checkbox"/></label>
                <button class="big" type="submit">"Create Health ID (subscribe)"</button>
            </form>
            <h2>"Lookup (responder view)"</h2>
            <form class="card" on:submit=submit_lookup>
                <label>"Phone"<input id="lk_phone" placeholder="+23480..."/></label>
                <label>"Full profile (authenticated)"
                    <select id="lk_full"><option value="false">"Public tier"</option><option value="true">"Full (auth)"</option></select>
                </label>
                <button class="big" type="submit">"Look up"</button>
            </form>
            <div id="healthResult" inner_html=move || health_html.get()></div>
        </section>
    }
}

pub async fn create_health(html: RwSignal<String>) {
    let one = |s: String| -> Vec<String> { if s.is_empty() { Vec::new() } else { vec![s] } };
    let body = json!({
        "subscriber_phone": input_val("hd_phone"),
        "blood_type": select_val("hd_blood"),
        "allergies": one(input_val("hd_allergies")),
        "conditions": one(input_val("hd_conditions")),
        "medications": one(input_val("hd_meds")),
        "emergency_contact": input_val("hd_contact"),
        "organ_donor": checked_val("hd_organ"),
    })
    .to_string();
    if let Some(v) = api_post_json("/healthid", &body).await {
        let id = v["id"].as_str().unwrap_or("");
        html.set(format!(
            "<div class=\"card result\">Health ID created: <code>{}</code> (encrypted store).</div>",
            id
        ));
    }
}

pub async fn lookup_health(html: RwSignal<String>) {
    let phone = input_val("lk_phone").replace('+', "%2B");
    let full = select_val("lk_full");
    if let Some(v) = api_get_json(&format!("/healthid/{}?full={}", phone, full)).await {
        let s = serde_json::to_string_pretty(&v).unwrap_or_default();
        html.set(format!("<pre class=\"card result\">{}</pre>", escape_html(&s)));
    } else {
        html.set("<div class=\"card result\">No Health ID found.</div>".to_string());
    }
}
