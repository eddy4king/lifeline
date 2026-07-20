use leptos::prelude::*;
use leptos::ev::MouseEvent;
use web_sys::window;

/// Full-bleed landing hero. Per PRD §13.6 the emergency CTA ("I need blood
/// now") is the single dominant, highest-contrast element above the fold and
/// must be tappable with zero loading/animation gating — it's a plain element
/// in the initial render tree, styled with critical CSS, and works on the
/// first click. The donor/blood-bank paths are lower-contrast secondary
/// actions; Health ID is a quiet tertiary link so the feature stays reachable
/// without diluting the emergency hierarchy.
///
/// Background parallax is cosmetic only: it degrades to a static image (the
/// base `scale(1.08)` in CSS) with zero JS cost when `prefers-reduced-motion`
/// is set, and never touches the CTA's interactivity.
#[component]
pub fn LandingPage(active: RwSignal<String>) -> impl IntoView {
    // (x, y) normalized to [-0.5, 0.5] from the hero center.
    let parallax = RwSignal::new((0f32, 0f32));
    // Cached prefers-reduced-motion lookup (set once, cheap).
    let reduced_cache = RwSignal::new(None::<bool>);
    let is_reduced = move || {
        if let Some(v) = reduced_cache.get() {
            return v;
        }
        let v = window()
            .and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok().flatten())
            .map(|m| m.matches())
            .unwrap_or(false);
        reduced_cache.set(Some(v));
        v
    };

    let on_move = move |ev: MouseEvent| {
        if is_reduced() {
            return;
        }
        let (w, h) = window()
            .map(|wnd| (wnd.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1.0),
                        wnd.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(1.0)))
            .unwrap_or((1.0, 1.0));
        let x = ev.client_x() as f32 / w as f32 - 0.5;
        let y = ev.client_y() as f32 / h as f32 - 0.5;
        parallax.set((x, y));
    };

    // Backdrop image shifts opposite the cursor for a cheap 3D depth feel.
    let bg_style = move || {
        let (x, y) = parallax.get();
        if is_reduced() {
            "transform: scale(1.08);".to_string()
        } else {
            format!(
                "transform: translate3d({}px, {}px, 0) scale(1.08);",
                x * -18.0,
                y * -12.0
            )
        }
    };

    view! {
        <section class="hero" on:mousemove=on_move>
            <div class="hero-bg" style=bg_style></div>

            <div class="hero-content">
                <div class="glass">
                    <div class="brand-row">
                        <span class="brand-mark">"🩸"</span>
                        <span class="brand-name">"LifeLine"</span>
                        <span class="brand-tag">"Lagos · Emergency Blood Network"</span>
                    </div>

                    <h1 class="hero-title">"When seconds count, help is already moving."</h1>
                    <p class="hero-sub">
                        "Real-time emergency blood matching for Lagos. Free to request. No account, no sign-up — just tap and we page the nearest compatible donors."
                    </p>

                    // DOMINANT CTA — the only thing that must earn the user's
                    // eye in a crisis. Plain button, solid red, instant tap.
                    <button
                        class="cta-emergency"
                        on:click=move |_| active.set("emergency".to_string())
                    >
                        <span class="cta-emergency-icon">"🚑"</span>
                        <span class="cta-emergency-label">"I need blood now"</span>
                    </button>

                    // Secondary, lower-contrast, time-to-spare paths. Distinct
                    // accents (donor = amber, institution = slate) so the two
                    // consumer paths and the institutional path read differently.
                    <div class="cta-secondary">
                        <button
                            class="cta-role cta-donor"
                            on:click=move |_| active.set("donor".to_string())
                        >
                            <span class="role-ico">"🩸"</span>"I want to donate"
                        </button>
                        <button
                            class="cta-role cta-bank"
                            on:click=move |_| active.set("institution".to_string())
                        >
                            <span class="role-ico">"🏥"</span>"I'm a blood bank / hospital"
                        </button>
                    </div>

                    // Tertiary: keep Health ID reachable without competing with
                    // the emergency path (trade-off noted in the handoff).
                    <a
                        class="cta-tertiary"
                        href="#"
                        on:click=move |ev| {
                            ev.prevent_default();
                            active.set("healthid".to_string());
                        }
                    >"Emergency Health ID →"</a>

                    <p class="hero-foot">"Demo build · simulated Lagos data · backend Rust · frontend Leptos (WASM)"</p>
                </div>
            </div>
        </section>
    }
}
