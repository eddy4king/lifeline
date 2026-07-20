use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use js_sys::{global as js_global, JSON as JsJSON, Reflect as JsReflect};
use web_sys::{Document, HtmlScriptElement, Window};

/// Google Maps JS API key, read at runtime from `window.LIFELINE_GMAPS_KEY`
/// (set in `frontend/config.js`). Empty by default so the demo runs without a
/// key; set it there — no rebuild needed, just reload — to show the live map.
fn gmaps_key() -> String {
    let key = JsReflect::get(&js_global(), &JsValue::from_str("LIFELINE_GMAPS_KEY"))
        .ok()
        .and_then(|v| {
            if v.is_undefined() || v.is_null() {
                None
            } else {
                v.as_string()
            }
        })
        .unwrap_or_default();
    key.trim().to_string()
}

/// JS injected once: defines `lifelineInitMap` (called by the Maps API `callback`)
/// which renders the map, plots the simulated Lagos donors as markers, and opens a
/// hover InfoWindow (the "UI that hovers on the map") with the donor's verified
/// status, location, rank and availability. `lifelinePlotRequest` drops a red
/// marker for the user's own emergency request (called from Rust after POST).
const INIT_MAP_JS: &str = r#"
window.lifelineInitMap = function () {
  var map = new google.maps.Map(document.getElementById('lifeline-map'), {
    center: { lat: 6.5244, lng: 3.3792 },
    zoom: 11,
    mapTypeControl: false,
    streetViewControl: false
  });
  window.__lifelineMap = map;
  var info = new google.maps.InfoWindow();
  function show(marker, html) {
    info.setContent('<div class="map-info">' + html + '</div>');
    info.open(map, marker);
  }
  fetch('/api/donors').then(function (r) { return r.json(); }).then(function (donors) {
    donors.forEach(function (d) {
      var m = new google.maps.Marker({
        position: { lat: d.lat, lng: d.lng },
        map: map,
        title: d.blood_type + ' · ' + d.verification
      });
      m.addListener('mouseover', function () {
        var cls = (d.verification === 'LabVerified' || d.verification === 'Endorsed') ? 'verified' : 'self';
        show(m, '<b>' + d.blood_type + '</b> <span class="badge ' + cls + '">' + d.verification +
          '</span><br>' + d.city + ' · rank ' + d.ranking_score +
          '<br><span class="muted">' + d.availability + '</span>');
      });
      m.addListener('mouseout', function () { info.close(); });
    });
  }).catch(function (e) { console.warn('LifeLine: donor fetch failed', e); });

  window.lifelinePlotRequest = function (req) {
    if (window.__lifelineReqMarker) window.__lifelineReqMarker.setMap(null);
    var m = new google.maps.Marker({
      position: { lat: req.lat, lng: req.lng },
      map: map,
      icon: 'http://maps.google.com/mapfiles/ms/icons/red-dot.png',
      title: 'Emergency: ' + req.blood_type
    });
    window.__lifelineReqMarker = m;
    m.addListener('mouseover', function () {
      show(m, '<b>Emergency request</b><br>' + req.blood_type + ' · ' + req.hospital);
    });
    m.addListener('mouseout', function () { info.close(); });
    map.panTo({ lat: req.lat, lng: req.lng });
  };
  // Live "you are here" marker, updated as the receiver's position changes.
  window.lifelinePlotLive = function (p) {
    if (!window.__lifelineLiveMarker) {
      window.__lifelineLiveMarker = new google.maps.Marker({
        map: map,
        icon: 'http://maps.google.com/mapfiles/ms/icons/blue-dot.png',
        title: 'You (live)'
      });
    }
    window.__lifelineLiveMarker.setPosition({ lat: p.lat, lng: p.lng });
    map.panTo({ lat: p.lat, lng: p.lng });
  };
  // Plot a request / live position that arrived before the map finished loading.
  setInterval(function () {
    if (window.__lifelinePending && window.lifelinePlotRequest) {
      window.lifelinePlotRequest(window.__lifelinePending);
      window.__lifelinePending = null;
    }
    if (window.__lifelineLivePending && window.lifelinePlotLive) {
      window.lifelinePlotLive(window.__lifelineLivePending);
      window.__lifelineLivePending = null;
    }
  }, 500);
};
"#;

/// Inject the Maps API + init script. No-op (the Leptos fallback shows instead)
/// when no API key is configured.
fn inject_maps_script() {
    let window: Window = match web_sys::window() {
        Some(w) => w,
        None => return,
    };
    let doc: Document = match window.document() {
        Some(d) => d,
        None => return,
    };
    if gmaps_key().is_empty() {
        return;
    }

    // 1) define window.lifelineInitMap
    if let Ok(el) = doc.create_element("script") {
        if let Ok(s) = el.clone().dyn_into::<HtmlScriptElement>() {
            s.set_inner_html(INIT_MAP_JS);
            if let Some(body) = doc.body() {
                let _ = body.append_child(&el);
            }
        }
    }
    // 2) load the Maps API, which calls lifelineInitMap on ready
    if let Ok(el) = doc.create_element("script") {
        if let Ok(s) = el.clone().dyn_into::<HtmlScriptElement>() {
            s.set_src(&format!(
                "https://maps.googleapis.com/maps/api/js?key={}&callback=lifelineInitMap&v=weekly",
                gmaps_key()
            ));
            s.set_async(true);
            if let Some(body) = doc.body() {
                let _ = body.append_child(&el);
            }
        }
    }
}

/// Landing-page map: plots the simulated Lagos donor pool and the user's own
/// emergency request, with a hover InfoWindow on each marker.
#[component]
pub fn MapView() -> impl IntoView {
    let injected = std::rc::Rc::new(std::cell::Cell::new(false));
    Effect::new(move |_| {
        if injected.get() {
            return;
        }
        injected.set(true);
        inject_maps_script();
    });

    view! {
        <div class="map-wrap">
            <div id="lifeline-map" class="map"></div>
            <div class="map-legend">
                <span class="dot donor"></span>"Donor"
                <span class="dot req"></span>"Your request"
            </div>
            {move || {
                if gmaps_key().is_empty() {
                    Some(view! {
                        <div class="map-fallback">
                            "Live map disabled — add your key to "
                            <code>"frontend/config.js"</code>
                            " (window.LIFELINE_GMAPS_KEY) and reload."
                        </div>
                    })
                } else {
                    None
                }
            }}
        </div>
    }
}

/// Plot the user's emergency request on the map (called from the submit handler).
/// Safe no-op until the Maps API has loaded. Because the request may arrive
/// before the map script is ready, we stash it on `window.__lifelinePending`;
/// the injected JS polls that and calls `lifelinePlotRequest` once available.
pub fn plot_request(lat: f64, lng: f64, blood_type: &str, hospital: &str) {
    if gmaps_key().is_empty() {
        return;
    }
    let req = serde_json::json!({
        "lat": lat,
        "lng": lng,
        "blood_type": blood_type,
        "hospital": hospital,
    })
    .to_string();
    if let Ok(val) = JsJSON::parse(&req) {
        let _ = JsReflect::set(
            &js_global(),
            &JsValue::from_str("__lifelinePending"),
            &val,
        );
    }
}

/// Plot the user's live position on the map (called as the geolocation watch
/// updates). Stashed on `window.__lifelineLivePending` if the map isn't ready
/// yet, and flushed by the injected JS poller. Blue "you are here" marker.
pub fn plot_live(lat: f64, lng: f64) {
    if gmaps_key().is_empty() {
        return;
    }
    let p = serde_json::json!({ "lat": lat, "lng": lng }).to_string();
    if let Ok(val) = JsJSON::parse(&p) {
        let _ = JsReflect::set(
            &js_global(),
            &JsValue::from_str("__lifelineLivePending"),
            &val,
        );
    }
}
