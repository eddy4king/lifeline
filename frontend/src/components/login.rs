use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::api::api_post_json;
use crate::dom::{input_val, select_val};
use crate::session::set_token;
use serde_json::json;

/// Compact OTP login (demo returns the code in the response, so it's one tap).
/// `id_prefix` keeps element ids unique across the sections that embed it.
#[component]
pub fn LoginBar(id_prefix: &'static str, default_role: &'static str) -> impl IntoView {
    let status = RwSignal::new(String::new());
    let phone_id = format!("{}_phone", id_prefix);
    let role_id = format!("{}_role", id_prefix);
    let code_id = format!("{}_code", id_prefix);

    // Each handler gets its own owned copies so the markup can still use the
    // original ids (the closures would otherwise move them out of scope). The
    // clones happen inside the handler so the click closures stay `Fn`.
    let send_phone = phone_id.clone();
    let send_role = role_id.clone();
    let send = move |_| {
        let p = send_phone.clone();
        let r = send_role.clone();
        spawn_local(async move {
            let body = json!({ "phone": input_val(&p), "role": select_val(&r) }).to_string();
            match api_post_json("/auth/request-otp", &body).await {
                Some(v) => status.set(format!("Code sent (dev): {}", v["otp"].as_str().unwrap_or(""))),
                None => status.set("Failed to send code.".into()),
            }
        });
    };

    let verify_phone = phone_id.clone();
    let verify_role = role_id.clone();
    let verify_code = code_id.clone();
    let verify = move |_| {
        let p = verify_phone.clone();
        let r = verify_role.clone();
        let c = verify_code.clone();
        spawn_local(async move {
            let body = json!({
                "phone": input_val(&p),
                "role": select_val(&r),
                "otp": input_val(&c),
            })
            .to_string();
            match api_post_json("/auth/verify-otp", &body).await {
                Some(v) => match v["token"].as_str() {
                    Some(t) => {
                        set_token(t.to_string());
                        status.set("Logged in.".into());
                    }
                    None => status.set("Invalid code.".into()),
                },
                None => status.set("Verification failed.".into()),
            }
        });
    };

    view! {
        <div class="card login">
            <div class="muted">"Sign in (OTP) to use this section:"</div>
            <label>"Role"
                <select id=role_id>
                    <option value="donor" selected=move || default_role == "donor">"Donor"</option>
                    <option value="requester" selected=move || default_role == "requester">"Emergency Health ID"</option>
                    <option value="institution" selected=move || default_role == "institution">"Blood bank"</option>
                </select>
            </label>
            <label>"Phone"<input id=phone_id placeholder="+23480..."/></label>
            <button class="big" on:click=send>"Send code"</button>
            <label>"Code"<input id=code_id placeholder="6-digit"/></label>
            <button class="big" on:click=verify>"Verify"</button>
            <div class="muted">{move || status.get()}</div>
        </div>
    }
}
