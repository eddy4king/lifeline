use leptos::prelude::*;

/// Blood-bank inventory animation for the institution screen. Redesigned as a
/// real blood-bank cooler: a steel fridge with a glass door, shelves holding
/// rounded blood-bag pouches (with hangers + labels), an LED + LCD temp readout,
/// and a scan sweep. One bag is flagged low-stock and pulses. Each pouch keeps
/// the `.bag.sway` class for the 3D breathing/sway upgrade.
#[component]
pub fn BankStage(active: RwSignal<String>) -> impl IntoView {
    view! {
        <Show when=move || active.get() == "institution">
            <div class="stage">
                <div class="stage-title">"Blood bank - inventory"</div>
                <svg class="bank" viewBox="0 0 200 200">
                    <defs>
                        <linearGradient id="fridgeGrad" x1="0" y1="0" x2="1" y2="0">
                            <stop offset="0%" stop-color="#eef3f8"/>
                            <stop offset="50%" stop-color="#dbe4ee"/>
                            <stop offset="100%" stop-color="#c4d0dd"/>
                        </linearGradient>
                        <linearGradient id="glassGrad" x1="0" y1="0" x2="1" y2="1">
                            <stop offset="0%" stop-color="#bcd6ea" stop-opacity="0.45"/>
                            <stop offset="100%" stop-color="#7fa8c9" stop-opacity="0.18"/>
                        </linearGradient>
                        <linearGradient id="bagRed" x1="0" y1="0" x2="0" y2="1">
                            <stop offset="0%" stop-color="#ff5d6c"/><stop offset="100%" stop-color="#c01f33"/>
                        </linearGradient>
                        <linearGradient id="bagAmber" x1="0" y1="0" x2="0" y2="1">
                            <stop offset="0%" stop-color="#f59e4b"/><stop offset="100%" stop-color="#cf6f12"/>
                        </linearGradient>
                        <linearGradient id="bagDark" x1="0" y1="0" x2="0" y2="1">
                            <stop offset="0%" stop-color="#a83232"/><stop offset="100%" stop-color="#6e1414"/>
                        </linearGradient>
                        <linearGradient id="bagRose" x1="0" y1="0" x2="0" y2="1">
                            <stop offset="0%" stop-color="#f0809a"/><stop offset="100%" stop-color="#c14b66"/>
                        </linearGradient>
                        <linearGradient id="scanGrad" x1="0" y1="0" x2="0" y2="1">
                            <stop offset="0%" stop-color="#38bdf8" stop-opacity="0"/>
                            <stop offset="50%" stop-color="#38bdf8" stop-opacity="0.55"/>
                            <stop offset="100%" stop-color="#38bdf8" stop-opacity="0"/>
                        </linearGradient>
                        <path id="pouch" d="M0 6 C0 2 3 0 7 0 L21 0 C25 0 28 2 28 6 L28 30 C28 34 25 36 21 36 L7 36 C3 36 0 34 0 30 Z"/>
                    </defs>

                    // fridge body + glass door
                    <rect x="26" y="14" width="148" height="172" rx="16" fill="url(#fridgeGrad)" stroke="#aebccd" stroke-width="1.5"/>
                    <rect x="36" y="24" width="128" height="152" rx="10" fill="url(#glassGrad)" stroke="#9fb4c9" stroke-width="1"/>
                    <rect x="158" y="44" width="7" height="112" rx="3" fill="#94a3b8"/>
                    // shelves
                    <line x1="36" y1="82" x2="164" y2="82" stroke="#b9c7d6" stroke-width="2"/>
                    <line x1="36" y1="136" x2="164" y2="136" stroke="#b9c7d6" stroke-width="2"/>

                    // temp readout
                    <circle class="led" cx="150" cy="20" r="3.2" fill="#1b9c5d"/>
                    <text class="temp" x="118" y="23" fill="#334155" font-size="8" font-weight="700" font-family="sans-serif">4 C</text>

                    // blood-bag pouches (each keeps .bag.sway for 3D breathing)
                    <g class="bag sway" transform="translate(44,34)"><use href="#pouch" fill="url(#bagRed)"/><rect x="10" y="-4" width="8" height="6" rx="2" fill="#94a3b8"/><rect x="6" y="10" width="16" height="9" rx="2" fill="#fff" opacity="0.9"/></g>
                    <g class="bag sway" transform="translate(84,34)"><use href="#pouch" fill="url(#bagAmber)"/><rect x="10" y="-4" width="8" height="6" rx="2" fill="#94a3b8"/><rect x="6" y="10" width="16" height="9" rx="2" fill="#fff" opacity="0.9"/></g>
                    <g class="bag sway" transform="translate(124,34)"><use href="#pouch" fill="url(#bagDark)"/><rect x="10" y="-4" width="8" height="6" rx="2" fill="#94a3b8"/><rect x="6" y="10" width="16" height="9" rx="2" fill="#fff" opacity="0.9"/></g>
                    <g class="bag sway" transform="translate(44,90)"><use href="#pouch" fill="url(#bagRose)"/><rect x="10" y="-4" width="8" height="6" rx="2" fill="#94a3b8"/><rect x="6" y="10" width="16" height="9" rx="2" fill="#fff" opacity="0.9"/></g>
                    <g class="bag sway" transform="translate(84,90)"><use href="#pouch" fill="url(#bagRed)"/><rect x="10" y="-4" width="8" height="6" rx="2" fill="#94a3b8"/><rect x="6" y="10" width="16" height="9" rx="2" fill="#fff" opacity="0.9"/></g>
                    <g class="bag sway low-stock" transform="translate(124,90)"><use href="#pouch" fill="#f3c9cf"/><use href="#pouch" class="bag-shell" fill="none" stroke="#d7263d" stroke-width="1.5"/><rect x="10" y="-4" width="8" height="6" rx="2" fill="#94a3b8"/><rect x="6" y="10" width="16" height="9" rx="2" fill="#fff" opacity="0.9"/></g>
                    <g class="bag sway" transform="translate(84,144)"><use href="#pouch" fill="url(#bagDark)"/><rect x="10" y="-4" width="8" height="6" rx="2" fill="#94a3b8"/><rect x="6" y="10" width="16" height="9" rx="2" fill="#fff" opacity="0.9"/></g>

                    // scan sweep
                    <rect class="scan" x="36" y="24" width="128" height="14" rx="6" fill="url(#scanGrad)" opacity="0"/>
                </svg>
                <div class="stage-caption">"Real-time regional supply at a glance."</div>
            </div>
        </Show>
    }
}
