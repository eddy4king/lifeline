use leptos::prelude::*;
use wasm_bindgen::prelude::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use js_sys::Reflect as JsReflect;

/// Tracks the device's live geolocation via `navigator.geolocation.watchPosition`
/// and exposes it as reactive signals. One instance per role screen; `start()`
/// kicks off watching (and the browser permission prompt) — call it when the
/// role screen becomes active. `pos` holds `(lat, lng)` once a fix is available;
/// `status` is one of idle | locating | live | denied | unavailable.
///
/// Coordinates are read out of the GeolocationPosition via `js_sys::Reflect`
/// so we don't depend on the extra web-sys position/error feature flags.
#[derive(Clone, Copy)]
pub struct LiveLocation {
    pub pos: RwSignal<Option<(f64, f64)>>,
    pub status: RwSignal<String>,
}

impl LiveLocation {
    pub fn new() -> Self {
        Self {
            pos: RwSignal::new(None),
            status: RwSignal::new("idle".to_string()),
        }
    }

    /// Begin watching the device position. Safe to call more than once (the
    /// caller should guard with a one-shot flag); each call just attaches
    /// another watcher, which is harmless for a demo.
    pub fn start(&self) {
        let window = match web_sys::window() {
            Some(w) => w,
            None => return,
        };
        let geo = match window.navigator().geolocation() {
            Ok(g) => g,
            Err(_) => {
                self.status.set("unavailable".to_string());
                return;
            }
        };
        self.status.set("locating".to_string());

        let pos = self.pos;
        let status = self.status;
        let success = Closure::wrap(Box::new(move |ev: js_sys::Object| {
            let coords = JsReflect::get(&ev, &JsValue::from_str("coords")).ok();
            let (lat, lng) = match coords {
                Some(c) => (
                    JsReflect::get(&c, &JsValue::from_str("latitude")).ok().and_then(|v| v.as_f64()),
                    JsReflect::get(&c, &JsValue::from_str("longitude")).ok().and_then(|v| v.as_f64()),
                ),
                None => (None, None),
            };
            if let (Some(lat), Some(lng)) = (lat, lng) {
                pos.set(Some((lat, lng)));
                status.set("live".to_string());
            }
        }) as Box<dyn FnMut(js_sys::Object)>);

        let status_err = self.status;
        let err = Closure::wrap(Box::new(move |e: js_sys::Object| {
            let code = JsReflect::get(&e, &JsValue::from_str("code"))
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0);
            status_err.set(if code == 1.0 { "denied" } else { "unavailable" }.to_string());
        }) as Box<dyn FnMut(js_sys::Object)>);

        let _ = geo.watch_position_with_error_callback(
            success.as_ref().unchecked_ref(),
            Some(err.as_ref().unchecked_ref()),
        );
        success.forget();
        err.forget();
    }
}

impl Default for LiveLocation {
    fn default() -> Self {
        Self::new()
    }
}

/// Small "live location" indicator: a pulsing dot + status text. Reused on the
/// donor, blood-bank and receiver screens so live tracking reads consistently.
#[component]
pub fn LiveBadge(loc: LiveLocation) -> impl IntoView {
    let text = move || match loc.status.get().as_str() {
        "live" => match loc.pos.get() {
            Some((lat, lng)) => format!("Live location · {:.4}, {:.4}", lat, lng),
            None => "Locating…".to_string(),
        },
        "locating" => "Locating…".to_string(),
        "denied" => "Location denied — enable in browser settings".to_string(),
        "unavailable" => "Location unavailable".to_string(),
        _ => "Live location off".to_string(),
    };
    view! {
        <span class="live-loc">
            <span class="live-dot" class:on=move || loc.status.get() == "live"></span>
            <span class="live-text">{text}</span>
        </span>
    }
}
