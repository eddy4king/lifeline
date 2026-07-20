use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::components::landing::LandingPage;
use crate::components::stage::StageRail;
use crate::pages::donor::{load_donors, DonorPage};
use crate::pages::emergency::EmergencyPage;
use crate::pages::health_id::HealthIdPage;
use crate::pages::institution::{load_institutions, InstitutionPage};

#[component]
pub fn App() -> impl IntoView {
    // Boot to the landing hero; picking a role swaps in the role screens.
    let active = RwSignal::new("landing".to_string());
    let emergency_html = RwSignal::new(String::new());
    let donor_html = RwSignal::new(String::new());
    let inst_html = RwSignal::new(String::new());
    let health_html = RwSignal::new(String::new());
    let last_request_id = RwSignal::new(String::new());
    let ambulance_sent = RwSignal::new(false);

    let is_landing = move || active.get() == "landing";

    view! {
        <Show when=is_landing fallback=move || {
            view! {
                <header class="topbar">
                    <button class="brand" on:click=move |_| active.set("landing".to_string())>
                        "🩸 LifeLine "<span class="tag">"Lagos · Demo"</span>
                    </button>
                    <nav class="roles">
                        <button class="role emergency" on:click=move |_| active.set("emergency".to_string())>"I need blood now"</button>
                        <button class="role" on:click=move |_| { active.set("donor".to_string()); spawn_local(load_donors(donor_html)); }>"I want to donate"</button>
                        <button class="role" on:click=move |_| { active.set("institution".to_string()); spawn_local(load_institutions(inst_html)); }>"I'm a blood bank / hospital"</button>
                        <button class="role" on:click=move |_| active.set("healthid".to_string())>"Emergency Health ID"</button>
                    </nav>
                </header>
                <main>
                    <div class="layout">
                        <div class="screens">
                            <EmergencyPage
                                active=active
                                emergency_html=emergency_html
                                last_request_id=last_request_id
                                ambulance_sent=ambulance_sent
                            />
                            <DonorPage active=active donor_html=donor_html/>
                            <InstitutionPage active=active inst_html=inst_html/>
                            <HealthIdPage active=active health_html=health_html/>
                        </div>
                        <StageRail active=active ambulance_sent=ambulance_sent/>
                    </div>
                </main>
                <footer class="foot">"Demo build · simulated Lagos data · backend: Rust (actix-web) · frontend: Leptos (WASM) · notifications & maps mocked."</footer>
            }
        }>
            <LandingPage active=active/>
        </Show>
    }
}
