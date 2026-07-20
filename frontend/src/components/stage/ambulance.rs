use leptos::prelude::*;

/// Ambulance roll-out animation for the emergency screen. Redesigned as a
/// recognizable emergency van (rounded body, windshield + side windows, red
/// stripe, roof light bar that flashes, wheels with hubcaps) while keeping the
/// exact animated group classes: `.chassis`, `.siren`, `.siren-beam`, `.wheel`,
/// `.spokes`, `.speed-lines`, `.exhaust`. Idle ambient motion (light flash,
/// suspension bob, road creep) plus a triggered `.go` launch sequence.
#[component]
pub fn AmbulanceStage(active: RwSignal<String>, ambulance_sent: RwSignal<bool>) -> impl IntoView {
    view! {
        <Show when=move || active.get() == "emergency">
            <div class="stage">
                <div class="stage-title">"Ambulance - on standby"</div>
                <div class="amb-track">
                    <svg class="road" viewBox="0 0 400 40" preserveAspectRatio="none">
                        <g class="road-marks">
                            <rect x="0" y="16" width="24" height="6" rx="3" fill="#cbd5e1"/>
                            <rect x="48" y="16" width="24" height="6" rx="3" fill="#cbd5e1"/>
                            <rect x="96" y="16" width="24" height="6" rx="3" fill="#cbd5e1"/>
                            <rect x="144" y="16" width="24" height="6" rx="3" fill="#cbd5e1"/>
                            <rect x="192" y="16" width="24" height="6" rx="3" fill="#cbd5e1"/>
                            <rect x="240" y="16" width="24" height="6" rx="3" fill="#cbd5e1"/>
                            <rect x="288" y="16" width="24" height="6" rx="3" fill="#cbd5e1"/>
                            <rect x="336" y="16" width="24" height="6" rx="3" fill="#cbd5e1"/>
                            <rect x="384" y="16" width="24" height="6" rx="3" fill="#cbd5e1"/>
                        </g>
                    </svg>

                    <svg class="ambulance" class:go=move || ambulance_sent.get() viewBox="0 0 220 130">
                        <defs>
                            <linearGradient id="bodyGrad" x1="0" y1="0" x2="0" y2="1">
                                <stop offset="0%" stop-color="#ffffff"/>
                                <stop offset="100%" stop-color="#e6ebf1"/>
                            </linearGradient>
                            <linearGradient id="glassGrad" x1="0" y1="0" x2="0" y2="1">
                                <stop offset="0%" stop-color="#cfe6f7"/>
                                <stop offset="100%" stop-color="#9cc3e0"/>
                            </linearGradient>
                            <radialGradient id="hubGrad" cx="40%" cy="35%" r="70%">
                                <stop offset="0%" stop-color="#e2e8f0"/>
                                <stop offset="100%" stop-color="#64748b"/>
                            </radialGradient>
                        </defs>

                        // speed lines - streak in on launch
                        <g class="speed-lines">
                            <rect x="-40" y="60" width="30" height="3" rx="1.5" fill="#94a3b8"/>
                            <rect x="-55" y="74" width="24" height="3" rx="1.5" fill="#94a3b8"/>
                            <rect x="-35" y="88" width="34" height="3" rx="1.5" fill="#94a3b8"/>
                        </g>

                        // chassis: everything above the axles, bobs together
                        <g class="chassis">
                            <rect class="siren-beam" x="104" y="8" width="5" height="22" rx="2.5" fill="#ff3b3b" opacity="0"/>
                            // roof light bar (flashes)
                            <rect class="siren" x="82" y="30" width="48" height="11" rx="5.5" fill="#ff3b3b"/>
                            <circle cx="94" cy="35.5" r="3" fill="#fff" opacity="0.85"/>
                            <circle cx="118" cy="35.5" r="3" fill="#fff" opacity="0.85"/>
                            // body
                            <rect x="28" y="46" width="152" height="46" rx="13" fill="url(#bodyGrad)" stroke="#cbd5e1" stroke-width="1.5"/>
                            // red side stripe + cross emblem
                            <rect x="28" y="80" width="152" height="7" rx="3" fill="#d7263d"/>
                            <circle cx="66" cy="67" r="11" fill="#fff" stroke="#d7263d" stroke-width="1.5"/>
                            <path d="M66 61 v12 M60 67 h12" stroke="#d7263d" stroke-width="3" stroke-linecap="round"/>
                            // cab windshield + side windows (van faces right)
                            <path d="M162 46 L180 54 L180 72 L162 72 Z" fill="url(#glassGrad)" stroke="#b9d3e6" stroke-width="1"/>
                            <rect x="116" y="53" width="32" height="14" rx="3" fill="url(#glassGrad)" stroke="#b9d3e6" stroke-width="1"/>
                            <line x1="132" y1="53" x2="132" y2="67" stroke="#b9d3e6" stroke-width="1.5"/>
                            // headlight + bumper + taillight
                            <circle cx="182" cy="80" r="4" fill="#fff3b0"/>
                            <rect x="24" y="88" width="160" height="7" rx="3.5" fill="#cbd5e1"/>
                            <circle cx="31" cy="80" r="3" fill="#ff6b6b"/>
                        </g>

                        // wheels (outside chassis so bob doesn't distort them)
                        <g class="wheel" transform="translate(62,104)">
                            <circle r="13" fill="#1c2430"/>
                            <circle r="6.5" fill="url(#hubGrad)"/>
                            <g class="spokes">
                                <line x1="-9" y1="0" x2="9" y2="0" stroke="#cbd5e1" stroke-width="2"/>
                                <line x1="0" y1="-9" x2="0" y2="9" stroke="#cbd5e1" stroke-width="2"/>
                                <line x1="-6" y1="-6" x2="6" y2="6" stroke="#cbd5e1" stroke-width="2"/>
                                <line x1="-6" y1="6" x2="6" y2="-6" stroke="#cbd5e1" stroke-width="2"/>
                            </g>
                        </g>
                        <g class="wheel" transform="translate(152,104)">
                            <circle r="13" fill="#1c2430"/>
                            <circle r="6.5" fill="url(#hubGrad)"/>
                            <g class="spokes">
                                <line x1="-9" y1="0" x2="9" y2="0" stroke="#cbd5e1" stroke-width="2"/>
                                <line x1="0" y1="-9" x2="0" y2="9" stroke="#cbd5e1" stroke-width="2"/>
                                <line x1="-6" y1="-6" x2="6" y2="6" stroke="#cbd5e1" stroke-width="2"/>
                                <line x1="-6" y1="6" x2="6" y2="-6" stroke="#cbd5e1" stroke-width="2"/>
                            </g>
                        </g>

                        // exhaust puffs
                        <g class="exhaust">
                            <circle cx="20" cy="98" r="4" fill="#cbd5e1"/>
                            <circle cx="14" cy="94" r="3" fill="#cbd5e1"/>
                            <circle cx="8" cy="99" r="3.5" fill="#cbd5e1"/>
                        </g>
                    </svg>
                </div>
                <div class="stage-caption">"Hit send - it rolls out to the hospital."</div>
            </div>
        </Show>
    }
}
