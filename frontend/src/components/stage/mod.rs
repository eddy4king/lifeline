pub mod ambulance;
pub mod bank;
pub mod donate;
pub mod health;

use leptos::prelude::*;

use ambulance::AmbulanceStage;
use bank::BankStage;
use donate::DonateStage;
use health::HealthStage;

/// Right-rail animated "stage" that changes per active role. `ambulance_sent`
/// gates the ambulance roll-out animation so it only plays after a request is
/// actually dispatched (PRD: the emergency path must feel responsive).
#[component]
pub fn StageRail(active: RwSignal<String>, ambulance_sent: RwSignal<bool>) -> impl IntoView {
    view! {
        <aside class="stage-rail">
            <AmbulanceStage active=active ambulance_sent=ambulance_sent/>
            <DonateStage active=active/>
            <BankStage active=active/>
            <HealthStage active=active/>
        </aside>
    }
}
