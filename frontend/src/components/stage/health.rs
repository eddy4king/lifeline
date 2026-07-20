use leptos::prelude::*;

/// Emergency Health ID card animation for the health-id screen. Upgraded to a
/// modern, realistic card: EMV chip, contactless (NFC) waves, a holder avatar,
/// a prominent (and product-critical) blood-type pill, and a proper QR block.
/// The card tilts in true perspective via `.card-float`; `.card-shadow` scales
/// independently as it floats; `.scan` reveals data; `.verified-stamp` resolves
/// once a scan "completes". Idle + triggered states preserved.
#[component]
pub fn HealthStage(active: RwSignal<String>) -> impl IntoView {
    view! {
        <Show when=move || active.get() == "healthid">
            <div class="stage">
                <div class="stage-title">"Emergency Health ID"</div>
                <svg class="health" viewBox="0 0 200 200">
                    <defs>
                        <linearGradient id="cardGrad" x1="0" y1="0" x2="1" y2="1">
                            <stop offset="0%" stop-color="#111c33"/>
                            <stop offset="55%" stop-color="#0b1322"/>
                            <stop offset="100%" stop-color="#1b2942"/>
                        </linearGradient>
                        <linearGradient id="chipGrad" x1="0" y1="0" x2="1" y2="1">
                            <stop offset="0%" stop-color="#f6e7a8"/>
                            <stop offset="45%" stop-color="#e7c25a"/>
                            <stop offset="100%" stop-color="#b8932f"/>
                        </linearGradient>
                        <linearGradient id="redGrad" x1="0" y1="0" x2="1" y2="0">
                            <stop offset="0%" stop-color="#ef4254"/>
                            <stop offset="100%" stop-color="#c01f33"/>
                        </linearGradient>
                        <linearGradient id="sheen-gradient" x1="0" y1="0" x2="1" y2="1">
                            <stop offset="30%" stop-color="#ffffff" stop-opacity="0"/>
                            <stop offset="50%" stop-color="#ffffff" stop-opacity="0.28"/>
                            <stop offset="70%" stop-color="#ffffff" stop-opacity="0"/>
                        </linearGradient>
                        <radialGradient id="avatarGrad" cx="50%" cy="35%" r="70%">
                            <stop offset="0%" stop-color="#475569"/>
                            <stop offset="100%" stop-color="#1e293b"/>
                        </radialGradient>
                    </defs>

                    // soft contact shadow - scales independently of the card float
                    <ellipse class="card-shadow" cx="100" cy="188" rx="46" ry="7" fill="#0f172a" opacity="0.18"/>

                    <g class="card-float">
                        // card body + edge highlight
                        <rect class="card-body" x="44" y="24" width="112" height="152" rx="16" fill="url(#cardGrad)" stroke="#243049" stroke-width="1.5"/>
                        <rect x="48" y="28" width="104" height="144" rx="13" fill="none" stroke="#ffffff" stroke-opacity="0.10"/>

                        // header band with wordmark + cross emblem
                        <path d="M44 40 q0 -16 16 -16 h80 q16 0 16 16 v14 h-112 z" fill="url(#redGrad)"/>
                        <text x="58" y="46" fill="#fff" font-size="10" font-weight="700" letter-spacing="1.5" font-family="sans-serif">LIFELINE</text>
                        <g transform="translate(132,33)">
                            <rect x="0" y="0" width="14" height="14" rx="3" fill="#fff"/>
                            <path d="M7 3 v8 M3 7 h8" stroke="#c01f33" stroke-width="2.2" stroke-linecap="round"/>
                        </g>

                        // EMV chip
                        <g transform="translate(58,56)">
                            <rect width="22" height="17" rx="4" fill="url(#chipGrad)"/>
                            <path d="M0 6 h22 M0 11 h22 M8 0 v17 M15 0 v17" stroke="#8a6a1e" stroke-width="0.9" opacity="0.7"/>
                        </g>
                        // contactless waves
                        <g transform="translate(90,58)" fill="none" stroke="#cbd5e1" stroke-width="1.6" stroke-linecap="round" opacity="0.8">
                            <path d="M0 8 a5 5 0 0 1 0 -6"/>
                            <path d="M4 11 a9 9 0 0 1 0 -10"/>
                            <path d="M8 14 a13 13 0 0 1 0 -14"/>
                        </g>

                        // live indicator (pulses like a connected beacon)
                        <g class="header-icon" transform="translate(146,64)">
                            <circle r="4.5" fill="#1b9c5d"/>
                            <circle r="4.5" fill="none" stroke="#1b9c5d" stroke-width="1.4" opacity="0.5"/>
                        </g>

                        // holder avatar
                        <circle class="avatar" cx="66" cy="98" r="15" fill="url(#avatarGrad)" stroke="#334155" stroke-width="1"/>
                        <g class="avatar" transform="translate(66,98)" fill="#94a3b8">
                            <circle cx="0" cy="-4" r="5"/>
                            <path d="M-9 9 q9 -11 18 0 z"/>
                        </g>

                        // data rows: blood type is the product-critical field - shown loud
                        <text x="88" y="86" fill="#94a3b8" font-size="7" letter-spacing="1.2" font-family="sans-serif">BLOOD TYPE</text>
                        <g transform="translate(88,90)">
                            <rect width="58" height="22" rx="11" fill="url(#redGrad)"/>
                            <text x="29" y="15" fill="#fff" font-size="12" font-weight="800" text-anchor="middle" font-family="sans-serif">O-</text>
                        </g>
                        <g class="rows" stroke="#475569" stroke-width="3" stroke-linecap="round">
                            <line class="row" x1="88" y1="124" x2="146" y2="124"/>
                            <line class="row" x1="88" y1="136" x2="128" y2="136"/>
                        </g>

                        // QR block - drawn with finder patterns so it reads as scannable
                        <g class="qr" transform="translate(58,140)">
                            <rect width="34" height="34" rx="4" fill="#0f172a"/>
                            <g fill="#e2e8f0">
                                <rect x="2" y="2" width="9" height="9"/><rect x="4" y="4" width="5" height="5" fill="#0f172a"/>
                                <rect x="23" y="2" width="9" height="9"/><rect x="25" y="4" width="5" height="5" fill="#0f172a"/>
                                <rect x="2" y="23" width="9" height="9"/><rect x="4" y="25" width="5" height="5" fill="#0f172a"/>
                                <rect x="15" y="3" width="2" height="2"/><rect x="19" y="6" width="2" height="2"/>
                                <rect x="14" y="14" width="2" height="2"/><rect x="18" y="18" width="2" height="2"/>
                                <rect x="23" y="15" width="2" height="2"/><rect x="27" y="20" width="2" height="2"/>
                                <rect x="15" y="23" width="2" height="2"/><rect x="20" y="27" width="2" height="2"/>
                                <rect x="27" y="27" width="2" height="2"/>
                            </g>
                        </g>

                        // glossy sheen sweep
                        <rect class="card-sheen" x="44" y="24" width="112" height="152" rx="16" fill="url(#sheen-gradient)" opacity="0"/>

                        // scan beam (rides on top of the whole card stack)
                        <rect class="scan" x="44" y="24" width="112" height="10" rx="5" fill="#38bdf8" opacity="0.5"/>
                    </g>

                    // verified stamp - animates in once a scan "completes"
                    <g class="verified-stamp" transform="translate(150,150)">
                        <circle r="16" fill="#1b9c5d"/>
                        <path d="M-6 0 l4 5 l9 -11" stroke="#fff" stroke-width="3" fill="none" stroke-linecap="round" stroke-linejoin="round"/>
                    </g>
                </svg>
                <div class="stage-caption">"Encrypted - first responders scan in seconds."</div>
            </div>
        </Show>
    }
}
