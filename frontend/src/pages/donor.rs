use leptos::prelude::*;
use leptos::ev::SubmitEvent;
use wasm_bindgen_futures::spawn_local;

use crate::api::{api_get_json, api_post_json};
use crate::components::login::LoginBar;
use crate::dom::{input_val, select_val};
use crate::ui::{badge, fmt};
use serde_json::json;

#[component]
pub fn DonorPage(active: RwSignal<String>, donor_html: RwSignal<String>) -> impl IntoView {
    let class = move || if active.get() == "donor" { "screen active" } else { "screen" };

    let submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        spawn_local(register_donor(donor_html));
    };

    view! {
        <section id="donor" class=class>
            <h1>"Become a donor"</h1>
            <LoginBar id_prefix="lg_donor" default_role="donor"/>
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
