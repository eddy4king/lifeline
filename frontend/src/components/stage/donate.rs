use leptos::prelude::*;

/// Donation animation for the donor screen. Redesigned as a real donor scene:
/// an IV pole with a hanging blood bag (filling as the donor gives), a donor
/// arm with a cannula, a vitals monitor drawing an ECG, and a beating heart.
/// Uses gradients + soft contact shadows instead of flat boxes; keeps the
/// `.heart` / `.bag-fill` / `.drop` / `.ecg-line` animation hooks.
#[component]
pub fn DonateStage(active: RwSignal<String>) -> impl IntoView {
    view! {
        <Show when=move || active.get() == "donor">
            <div class="stage">
                <div class="stage-title">"Giving life"</div>
                <svg class="donate" viewBox="0 0 200 200">
                    <defs>
                        <linearGradient id="bagGrad" x1="0" y1="0" x2="0" y2="1">
                            <stop offset="0%" stop-color="#ff5d6c"/>
                            <stop offset="100%" stop-color="#c01f33"/>
                        </linearGradient>
                        <linearGradient id="skinGrad" x1="0" y1="0" x2="1" y2="1">
                            <stop offset="0%" stop-color="#f6cdaa"/>
                            <stop offset="100%" stop-color="#e7b083"/>
                        </linearGradient>
                        <linearGradient id="poleGrad" x1="0" y1="0" x2="1" y2="0">
                            <stop offset="0%" stop-color="#cbd5e1"/>
                            <stop offset="50%" stop-color="#f1f5f9"/>
                            <stop offset="100%" stop-color="#94a3b8"/>
                        </linearGradient>
                        <radialGradient id="heartGrad" cx="35%" cy="30%" r="80%">
                            <stop offset="0%" stop-color="#ff6b78"/>
                            <stop offset="100%" stop-color="#c01f33"/>
                        </radialGradient>
                        <clipPath id="bagClip">
                            <path d="M132 62 C132 56 137 54 143 54 L157 54 C163 54 168 56 168 62 L168 98 C168 104 163 106 157 106 L143 106 C137 106 132 104 132 98 Z"/>
                        </clipPath>
                    </defs>

                    // soft ground shadow under the scene
                    <ellipse cx="92" cy="184" rx="62" ry="7" fill="#0f172a" opacity="0.10"/>

                    // IV pole
                    <g>
                        <rect x="148" y="30" width="4" height="150" rx="2" fill="url(#poleGrad)"/>
                        <path d="M150 30 q-10 0 -14 6" fill="none" stroke="url(#poleGrad)" stroke-width="4" stroke-linecap="round"/>
                        <path d="M150 178 l-16 6 M150 178 l16 6" stroke="url(#poleGrad)" stroke-width="4" stroke-linecap="round"/>
                    </g>

                    // blood bag hanging from the hook
                    <path d="M132 62 C132 56 137 54 143 54 L157 54 C163 54 168 56 168 62 L168 98 C168 104 163 106 157 106 L143 106 C137 106 132 104 132 98 Z"
                          fill="#ffe3e3" stroke="#f3b6b6" stroke-width="2"/>
                    <g clip-path="url(#bagClip)">
                        <rect class="bag-fill" x="132" y="54" width="36" height="52" fill="url(#bagGrad)"/>
                    </g>
                    <rect x="141" y="64" width="18" height="13" rx="3" fill="#ffffff" opacity="0.92"/>
                    <text x="150" y="74" fill="#c01f33" font-size="8" font-weight="800" text-anchor="middle" font-family="sans-serif">O-</text>
                    // drip chamber + tubing to the arm
                    <rect x="148" y="106" width="4" height="11" rx="2" fill="#ffd9dd"/>
                    <path d="M150 117 C150 140 122 142 98 150" fill="none" stroke="#cbd5e1" stroke-width="3.5" stroke-linecap="round"/>
                    <g class="drop d1">
                        <circle cx="124" cy="132" r="3" fill="#c01f33"/>
                    </g>
                    <g class="drop d2">
                        <circle cx="110" cy="143" r="2.6" fill="#c01f33"/>
                    </g>

                    // donor arm + hand + cannula
                    <path d="M14 182 C40 172 72 160 100 150" fill="none" stroke="url(#skinGrad)" stroke-width="22" stroke-linecap="round"/>
                    <circle cx="20" cy="184" r="15" fill="url(#skinGrad)"/>
                    <path d="M96 150 l10 -3" stroke="#94a3b8" stroke-width="3" stroke-linecap="round"/>
                    <path d="M70 165 q22 -6 30 -14" fill="none" stroke="#7fa8d6" stroke-width="2" opacity="0.7"/>

                    // beating heart near the donor
                    <g class="heart-glow" transform="translate(46,70)">
                        <path d="M0 -6 c-7 -11 -25 -4 -18 9 c4 9 18 16 18 16 c0 0 14 -7 18 -16 c7 -13 -11 -20 -18 -9 z" fill="#c01f33" stroke="#c01f33" stroke-width="4"/>
                    </g>
                    <path class="heart" d="M46 64 c-7 -11 -25 -4 -18 9 c4 9 18 16 18 16 c0 0 14 -7 18 -16 c7 -13 -11 -20 -18 -9 z" fill="url(#heartGrad)"/>

                    // vitals monitor (ECG)
                    <g transform="translate(116,16)">
                        <rect width="70" height="40" rx="8" fill="#0b1220" stroke="#1e293b" stroke-width="1.5"/>
                        <text x="8" y="13" fill="#64748b" font-size="7" font-family="sans-serif">BPM 72</text>
                        <polyline class="ecg-line" points="8,30 20,30 26,30 30,20 34,38 40,30 56,30 62,30 66,24 70,30 78,30"
                                  fill="none" stroke="#34d399" stroke-width="2" stroke-linejoin="round" stroke-linecap="round"/>
                    </g>
                </svg>
                <div class="stage-caption">"One donation can save up to 3 lives."</div>
            </div>
        </Show>
    }
}
