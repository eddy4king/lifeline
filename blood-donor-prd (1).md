# Product Requirements Document
## LifeLine — Global Emergency Blood & Medical ID Network

**Version:** 0.1 (Draft)
**Author:** Eddy
**Status:** Concept / Pre-development

---

## 1. Executive Summary

LifeLine is a cross-platform application that matches urgent blood requests with verified nearby donors in real time, while giving every subscriber a portable Emergency Health ID that hospitals and first responders can access instantly. Blood banks and hospitals can register as institutional nodes, verify donors, and broadcast their own inventory needs. A reputation/ranking system builds trust into both the donor pool and the institutional network.

The core bet: **free, open blood matching drives adoption and life-saving impact; the ₦100/month (or local equivalent) Emergency Health ID subscription funds the platform** by selling personal peace-of-mind, not access to charity.

---

## 2. Problem Statement

- Urgent blood matching in most countries — Nigeria very much included — still runs on ad hoc WhatsApp/Facebook broadcasts, hospital corridors, and personal networks. This is slow, unverified, and fails exactly when speed matters most.
- Individuals rarely have their blood type, allergies, or conditions available to a stranger or first responder in an emergency.
- Blood banks operate in silos with no shared, real-time visibility into regional donor availability or inventory levels.
- Trust is the actual bottleneck, not awareness: fake donor listings, no-shows, and unverifiable blood banks make existing informal systems unreliable.

## 3. Goals

1. Reduce time-to-match for an urgent blood request from hours to minutes.
2. Give every subscriber an emergency-accessible medical profile, viewable by authorized responders via phone number or QR/NFC.
3. Let blood banks and hospitals register, verify, and manage donor relationships and inventory through the same network.
4. Build a ranking/reputation system that makes the platform self-policing as it scales, rather than requiring central moderation of every donor and institution.
5. Launch multi-country from day one in data model and architecture, even if go-to-market starts in one country.

## 4. Non-Goals (v1)

- Not a full electronic health record (EHR) system — the Emergency Health ID is a minimal, emergency-relevant subset of health data, not a medical chart.
- Not a blood bank inventory/logistics management system in v1 — institutional dashboards start read/write-light (post needs, confirm matches) rather than replacing existing hospital software.
- Not a telemedicine or ambulance-dispatch product, though it may integrate with those later.
- Not attempting to process payments for blood itself — blood donation stays non-commercial to comply with most countries' laws (WHO and most national regulations prohibit paid blood donation to avoid unsafe incentives).

## 5. Target Users

| Persona | Need |
|---|---|
| **Requester** (patient's family member, doctor, nurse) | Find a compatible, nearby, willing donor fast |
| **Donor** | Be found reliably when needed, without spam or unsafe requests; get recognition for donating |
| **Subscriber (Emergency Health ID holder)** | Be identifiable and treatable correctly if found unconscious or unable to communicate |
| **Blood bank / hospital admin** | Post real-time needs, verify local donors, see regional supply gaps |
| **First responder / ER staff** | Look up a patient's emergency profile by phone number in seconds |

## 6. Core Features

### 6.1 Emergency Request & Matching Engine (free, open)
- Requester submits blood type, unit count, hospital/location, urgency level.
- System matches against verified donors by blood type compatibility, geographic proximity, donor availability status (e.g., "eligible now" vs. "donated recently, ineligible until [date]"), and donor ranking.
- Matched donors receive SMS/push/USSD alert with accept/decline; requester sees live response status.
- Fallback broadcast tier (wider radius, lower-ranked matches) if no response within a configurable window.

### 6.2 Donor Registry (free)
- Registration: blood type (self-reported, later lab-verified), phone number (OTP-verified), location, donation history, eligibility windows (auto-calculated from last donation date, per WHO minimum-interval guidance).
- Verification tiers: **unverified** (self-reported) → **phone-verified** → **lab-verified** (blood type confirmed by a partnered lab or blood bank) → **institutionally-endorsed** (blood bank vouches for reliability based on donation history).

### 6.3 Emergency Health ID (paid subscription)
- Blood type, allergies, chronic conditions, current medications, emergency contacts, organ donor status.
- Accessible by phone-number lookup or QR/NFC card for offline scenarios (unconscious patient, no phone signal).
- Tiered visibility: full profile visible only to authenticated hospital/responder accounts; the public tier shows only blood type and an emergency-contact callback.
- This is the monetized layer — subscribers pay for their own safety net, not to access others' charity.

### 6.4 Blood Bank / Hospital Portal
- Institutional registration with a verification process (license number, physical address confirmation, admin contact).
- Post current inventory needs by blood type and urgency.
- Verify individual donors (elevates donor to "lab-verified" or "institutionally-endorsed" tier).
- View aggregated, anonymized regional donor availability — not raw personal data — to plan blood drives.
- Confirm completed donations, which feeds the ranking system.

### 6.5 Ranking / Reputation System
**Donor ranking factors:**
- Response rate to requests (accepted vs. ignored)
- Verified completed donations vs. no-shows
- Verification tier (lab-verified ranks above self-reported)
- Recency and frequency of donation (within safe medical intervals)
- Institutional endorsements

**Blood bank / hospital ranking factors:**
- Responsiveness to posted needs being fulfilled
- Accuracy of inventory postings (verified vs. later retracted)
- Donor-reported experience (safety, professionalism)
- Regulatory verification status

Rankings determine match priority (higher-ranked donors are contacted first in the initial wave) and are shown transparently so donors understand how to improve standing — this needs care to avoid gamification or discouraging new/first-time donors from ever appearing in early match waves; a "new donor boost" or separate on-ramp tier should offset this.

### 6.6 Account Types

Three distinct, persistent account types — not just a landing-page fork, but separate profile schemas and permissions:

1. **Donor account** — blood type, verification tier, location, availability/eligibility window, donation history, ranking score. Can be pinged for match requests.
2. **"I Need Blood" account** — created at the point of an emergency request (Section 13.1's fast-path signup), holds request history and, if the user chooses to subscribe, the Emergency Health ID. This account can later add a donor profile if the person also wants to donate, but the two roles are not merged by default, since a requester in crisis and a donor being matched have very different data needs and urgency.
3. **Blood bank / hospital account** — institutional profile, verification/license status, inventory postings, donor endorsements, ranking score.

A single phone number can hold more than one account type (e.g., someone who is both a donor and, at some point, a requester), but each account type has its own onboarding flow, data fields, and permissions rather than a single blended profile — this keeps the emergency path (Section 13.1) free of donor-specific fields it doesn't need, and vice versa.

## 7. Architecture

### 7.1 Why Tauri, and where it's a real constraint
Tauri 2.0 supports Windows, macOS, Linux, Android, and iOS from a single Rust + web-frontend codebase, which fits the "all platforms, one team" goal well for desktop and gives a genuine, if newer, path to mobile.

**Honest risk to flag:** Tauri's mobile support is materially younger and less battle-tested than Flutter or React Native, particularly around:
- Reliable background execution (needed for silent push/SMS-triggered wake-up when an emergency alert arrives)
- Push notification plumbing on iOS/Android (will likely need native plugin work, not pure webview)
- App store review scrutiny for health-adjacent, permission-heavy apps (contacts, location, notifications) tends to be stricter for less-common frameworks

Recommendation: build the **desktop and Linux/admin/blood-bank-portal side natively in Tauri now** (this is its strength), and treat **mobile as Tauri 2 mobile with native plugins for push/background**, budgeting extra QA time specifically for notification reliability — this is the single most failure-prone technical component, since the whole product lives or dies on "the alert actually reaches the donor in time."

### 7.2 High-level components
```
┌─────────────────────────────────────────────────┐
│  Clients (Tauri 2: Windows/macOS/Linux/iOS/Android) │
│  - Requester/Donor app                              │
│  - Blood Bank / Hospital admin portal (desktop-first)│
└───────────────┬───────────────────────────────────┘
                │ HTTPS / WebSocket
┌───────────────▼───────────────────────────────────┐
│  API Gateway (auth, rate limiting, request routing)  │
├───────────────────────────────────────────────────┤
│  Matching Service   │ Health-ID Service │ Ranking Svc │
├───────────────────────────────────────────────────┤
│  Notification Service (SMS/USSD/Push, country-routed)│
├───────────────────────────────────────────────────┤
│  Postgres (core data) │ Geospatial index (PostGIS)   │
│  Encrypted health-data store (separate, access-logged)│
└─────────────────────────────────────────────────────┘
```
- **Backend:** Rust (natural fit alongside Tauri — shared types/logic between client and server is a real advantage here), with PostgreSQL + PostGIS for geo-matching.
- **Notification layer:** must be country-aware from day one — SMS/USSD gateways differ entirely by country (e.g., a Nigerian aggregator won't route Kenyan or Indian traffic); plan for a pluggable provider-per-region architecture rather than one global SMS vendor.
- **Health data store:** kept logically and physically separate from general app data, with full access logging — this is the component regulators and auditors will scrutinize most.
- **Offline-first requirement:** donors in low-connectivity areas need SMS/USSD as a first-class interface, not an app-only afterthought — a smartphone-only design excludes a large share of the exact population most likely to be donors in many target regions.

### 7.3 Notification Escalation Strategy

No channel reaches a phone with zero connectivity — that's a physical limit, not a design gap. The real design question is how to escalate across channels so a donor with *some* form of connectivity (even signal-only, no data) is still reached fast:

1. **Push notification (primary)** — free, fastest, richest UI. Requires the donor to have data/wifi and the app installed with notifications enabled.
2. **SMS (first-class fallback, not an afterthought)** — triggers if push fails or times out (~10-30 second window). Works over cellular signal alone, no data required, works on any phone including feature phones. This is the channel that actually carries the product for a meaningful share of the donor base in lower-connectivity regions, so it must be built as a first-class part of the architecture from day one, not bolted on later.
3. **Flash call / missed-call trigger** — a short, low-cost call that appears as a missed call, prompting the donor to open the app or call back. Cheap, works on any phone with voice service, used as a second-tier escalation for donors who don't respond to SMS within the window.
4. **Voice/IVR call with recorded message** — for feature-phone users or areas where SMS delivery is unreliable. Most expensive and slowest per attempt, so this is a later-tier escalation, not a default channel.
5. **Widen geofence / re-broadcast to next-ranked donor** — if no channel gets a response within the configured window, move on rather than waiting indefinitely.

**Not pursued for MVP:** Cell Broadcast (the tech behind Amber Alerts) can reach every phone in an area without app installs, but requires direct telecom/government regulatory access — realistic only if the platform later gets institutional backing (e.g., a national blood transfusion service partnership), not achievable for a private app at MVP stage.

**Provider architecture implication:** since SMS/flash-call/IVR routing differs entirely by country, the notification service should be built as a pluggable, provider-per-region system (Section 7.2) rather than integrated with a single global vendor.

### 7.4 Location & Mapping (Google Maps Integration)

Distance to the nearest donor or blood bank needs real travel-relevant distance, not just straight-line coordinates — a donor 2km away across a river or highway may be further in actual travel time than one 5km away on a direct road. Google Maps covers this well:

- **Geocoding API** — converts addresses/landmarks into coordinates for donors and blood banks who don't have precise GPS input.
- **Distance Matrix / Directions API** — calculates real travel time and distance between requester, donor, and blood bank locations, and can surface an ETA to the requester ("nearest available donor is 12 minutes away") as part of the live status feature in Section 13.5.
- **Maps SDK / embedded map view** — for the blood bank portal (viewing nearby donor density) and for showing the requester a visual of matched donor/blood bank locations.

**Cost flag worth budgeting for now, not discovering later:** Google Maps APIs are metered and paid per call once you're past the free tier, and at 100,000+ users with repeated location lookups, this can become a real recurring cost line — worth modeling explicitly rather than assuming it's negligible. A cost-efficient pattern:

1. Use **PostGIS** (already in the architecture, Section 7.2) for the first-pass filter — cheaply narrow candidates to "donors within a rough radius" using your own database, which costs nothing per query.
2. Only call the **Google Distance Matrix API** for the small, already-filtered shortlist (e.g., top 10-20 nearby donors) to get precise travel time/ETA — this keeps the paid API calls proportional to actual matches, not every donor in the database.
3. Consider a cheaper or open alternative (Mapbox, or OpenStreetMap + OSRM self-hosted) for markets where Google Maps pricing or availability is a poor fit, especially since the notification architecture already plans for pluggable, per-region providers (Section 7.3) — the same pattern applies well to mapping.

### 7.5 Data model (sketch)
- `users` (phone-verified identity, auth)
- `donor_profiles` (blood type, verification tier, eligibility date, location, ranking score)
- `health_ids` (subscriber only, encrypted, access-logged)
- `institutions` (blood banks/hospitals, verification status, ranking score)
- `requests` (urgency, location, blood type, status, match history)
- `donations` (confirmed completions, feeds ranking)
- `endorsements` (institution → donor verification records)

## 8. Regulatory & Compliance — This Is the Real Gatekeeper

Being global multiplies this rather than simplifying it:
- **Health data law varies by country and is not optional** — GDPR (EU), HIPAA-adjacent expectations (US, though HIPAA technically applies to covered entities), NDPR (Nigeria), POPIA (South Africa), DPDP Act (India), etc. A single global data model needs per-region data residency and consent flows built in from the start, not retrofitted.
- **Blood donation itself is regulated differently by country** — who can donate, minimum intervals, screening requirements, and whether any form of incentive (even non-cash) is legal, all vary. A ranking system that looks like it "rewards" donation needs careful legal review per market to avoid resembling prohibited incentivization.
- **Medical liability** — if a matched donor turns out to be a bad blood-type match, or an Emergency Health ID is wrong/outdated and a responder acts on it, liability exposure is real. This likely requires clear terms-of-service disclaimers, but more importantly, a UX that makes "verified" vs. "self-reported" status unmistakable to anyone relying on it in an emergency.
- **Institutional trust/partnership is likely a hard requirement, not optional** — without at least one credible blood bank or health ministry partner in each launch country, the platform has no independent way to verify data accuracy, which undermines the entire trust premise.

## 9. Factors That Could Kill This Project

1. **Cold-start/two-sided marketplace problem** — a matching network is worthless with too few donors, and donors won't join a network with no requests yet. Needs a seeding strategy (partner with an existing blood bank's donor list) rather than organic growth alone.
2. **Notification reliability failure** — if a push/SMS alert arrives 20 minutes late, in an emergency that's a failed product, not a degraded one. This is the single highest-risk technical component given the Tauri-mobile background-execution concern above.
3. **Trust collapse from one bad incident** — one fake donor listing that leads to a wasted trip, or one leaked health record, could destroy credibility faster than growth can recover from it. Health data breaches carry outsized reputational and legal risk.
4. **Regulatory shutdown** — operating health-data or blood-facilitation services without proper registration in a given country can get an app banned or founders held liable; this isn't a "move fast" category of product.
5. **Donor fatigue / over-requesting** — if donors get too many requests, especially ones that don't match their real availability, they'll disengage or mute the app entirely, collapsing the response rate the whole ranking system depends on.
6. **Blood bank non-adoption** — if hospitals and blood banks see this as one more system to manually update alongside their existing (often paper-based) processes, they simply won't maintain it, and the verification layer collapses to "self-reported only," undermining trust.
7. **Monetization mismatch** — if the Emergency Health ID doesn't feel valuable enough on its own (people underestimate personal risk until it's too late), subscription conversion could be far below the 100k-user assumption, even if the free matching side is a runaway success.
8. **Global-from-day-one overreach** — spreading regulatory, localization, and partnership effort across many countries simultaneously, rather than proving the model deeply in one market first, is a classic way research-stage assumptions never get pressure-tested before money and effort are already spent widely.

## 10. Factors That Could Make This Succeed

1. **Genuine life-or-death utility** — this is one of the few product categories where usage is not discretionary; word-of-mouth growth potential is unusually high because people talk about the day this app found blood for their relative.
2. **Institutional endorsement compounds trust quickly** — once even one respected blood bank publicly backs the platform, donor and requester trust converts much faster than for a purely consumer product.
3. **Ranking system creates a self-reinforcing quality loop** — good donors get matched first, which rewards reliability, which improves overall network response rate, which improves outcomes, which improves institutional trust — a genuine flywheel if seeded correctly.
4. **Emergency Health ID has a natural secondary market** — schools, employers, sports clubs, and event organizers (marathons, religious pilgrimages, large gatherings) could sponsor or bulk-subscribe members, which is a faster path to 100k+ users than one-by-one consumer acquisition.
5. **Rust/Tauri shared codebase** genuinely reduces long-term engineering cost for a small team maintaining apps across five platforms plus institutional portals — a real structural advantage if the mobile-notification risk is managed early.
6. **Global architecture, local rollout** — building the data model and compliance framework multi-region from the start (without launching everywhere at once) means the second and third country launches are dramatically cheaper than the first, once the pattern is proven.

## 11. Recommended Phasing

| Phase | Focus |
|---|---|
| **0 — Validation** | One city, one blood bank partner, manual/semi-automated matching (even WhatsApp-based) to prove demand before writing production code |
| **1 — MVP** | Free matching + donor registry in one country; desktop + Android/iOS Tauri clients; SMS fallback; no Emergency Health ID monetization yet |
| **2 — Monetize** | Launch Emergency Health ID subscription; blood bank portal with verification workflows; ranking system live |
| **3 — Expand** | Second country, reusing the compliance/data-residency framework built in Phase 1; refine notification infrastructure per region |
| **4 — Institutional depth** | Inventory visibility, endorsement APIs, potential integration with existing hospital/blood-bank software rather than replacing it |

## 12. Key Metrics

- **Median time-to-match** for urgent requests (the core value metric)
- **Donor response rate** (accept/decline/ignore ratio)
- **Verified donor % of total registry** (trust indicator)
- **Emergency Health ID subscriber count and retention**
- **Blood bank partner count and portal engagement**
- **Notification delivery latency and failure rate** (leading indicator for #2 in the failure list above)

## 13. Efficiency, Scale, and User Experience Improvements

### 13.1 Onboarding — reduce to the minimum viable action per role
Every extra field at signup costs you donors and requesters at the exact moment they're most likely to abandon. Structure onboarding around **progressive disclosure**, not one long form:

- **Requester (emergency mode):** No account required to *submit* an urgent request — phone number + OTP + blood type + hospital name is the entire form. Everything else (full profile, subscription) can be completed after the emergency, not during it. Requiring a full signup before someone can ask for help in a crisis is a guaranteed drop-off point.
- **Donor:** Phone number + OTP + blood type + city is enough to enter the matchable pool. Location precision, availability windows, and verification can be added incrementally, with the app nudging completion later ("Add your exact area to get matched faster").
- **Institution:** A lightweight "claim your blood bank" flow (name, license number, phone verification) gets them live fast; full verification (document upload, address confirmation) happens asynchronously in the background without blocking their ability to post needs immediately — verified status is a badge that upgrades later, not a gate that blocks usage.
- **One universal rule:** nothing in the emergency request path should require more than 3 taps or 30 seconds from app open to request sent. Every additional field in that specific flow should have to justify its existence.

### 13.2 Error Minimization — the places a mistake is most costly
This is a life-safety product, so error-handling isn't just a technical nicety, it's the core of user trust:

- **Blood type compatibility logic must be the most heavily tested code in the entire system** — a hardcoded, unit-tested compatibility matrix (not ad hoc conditionals), with property-based tests covering every donor/recipient type combination, since a single wrong match here isn't a bug, it's a medical incident.
- **Never let self-reported blood type look identical to lab-verified blood type in the UI.** Every screen showing a match must visually distinguish verification tiers (e.g., a lab-verified badge vs. a plain "self-reported" label) so a requester or hospital never mistakes an unverified claim for a confirmed one.
- **Idempotent notification dispatch** — if the notification service retries a failed send, it must not double-alert a donor or create duplicate match records; use request IDs and delivery-confirmation tracking, not blind retries.
- **Dead-letter queue for failed alerts** — any notification that fails to deliver (bad number, carrier failure) should automatically escalate to the next-ranked donor rather than silently disappearing from the queue.
- **Automatic geofence expansion** — if no donor responds within a configurable window (e.g., 5 minutes), automatically widen the search radius and re-broadcast, rather than requiring the requester to manually retry.
- **Rate limiting and abuse detection** — cap how often a single phone number can trigger broadcast-level requests, and flag repeated no-shows or false requests for review, to prevent the network from being used to spam donors or as a prank vector.
- **Audit logging on all Emergency Health ID access** — every lookup of a subscriber's health data must be logged with who accessed it, when, and from which institution, both for accountability and because this is the kind of access log regulators will ask for first.

### 13.3 Scalability Architecture
- **Event-driven core:** matching, notification, and ranking updates should be message-queue driven (e.g., a Rust-native queue or Redis Streams/NATS), not synchronous request/response chains — this lets you scale each service independently and survive traffic spikes during mass-casualty events or regional emergencies, when request volume can spike far above baseline.
- **Geo-sharding:** partition donor and request data by region/country from the start, since matching is inherently local — this also keeps you naturally aligned with the per-country data residency requirements in Section 8.
- **Caching hot paths:** donor availability and ranking data should be cached (Redis) and invalidated on write, since match-time lookups need to be fast, but full consistency isn't required for a ranking number that updates on a slower cadence.
- **Provider redundancy:** never depend on a single SMS/push provider per country — build a failover chain (primary aggregator → secondary → USSD fallback) since notification delivery is the product's single point of failure, as flagged in Section 9.
- **Read replicas for institutional dashboards:** blood bank/hospital analytics queries should never run against the same database path as live emergency matching — isolate reporting workloads so a heavy dashboard query can never slow down an active emergency request.

### 13.4 Maintainability
- **Modular monorepo:** shared Rust types between the Tauri clients and backend (a real advantage of this stack) should live in a shared crate, so a change to the data model can't silently drift between client and server.
- **Feature flags for regional rollout:** since compliance and provider integrations differ per country, features should be flaggable per-region rather than hardcoded, so a new country launch is a configuration change, not a code fork.
- **Observability from day one:** structured logging, distributed tracing on the matching/notification path specifically, and alerting on notification delivery latency — this is the metric most likely to silently degrade and quietly erode trust before anyone notices.
- **Staged rollout per feature, not just per region:** ranking algorithm changes, matching radius changes, and UI changes should ship behind flags to a small percentage of users first, since this product's trust is easy to lose and slow to rebuild — an untested change that misfires during a real emergency is reputationally expensive in a way most consumer apps don't risk.
- **Automated testing investment weighted toward the matching/notification path,** not spread evenly — this is the 20% of the codebase where a bug has 80% of the real-world consequence.

### 13.5 Additional Features Worth Adding
- **Live request status for the requester** — "3 donors notified, 1 accepted, ETA 15 minutes" turns a black-box wait into a visible, reassuring process, which matters enormously to someone in crisis.
- **Post-donation follow-up flow** — a simple "thank you" and health check-in after a donation (non-monetary), which feeds the ranking system and also gives donors a reason to stay engaged with the app beyond the transactional moment.
- **Blood drive/event scheduling** — let blood banks post scheduled donation drives, not just urgent needs, giving the app a steady, non-emergency use case that keeps donors checking in.
- **Offline-accessible Emergency Health ID via QR/NFC** — critical for the scenario where a subscriber is found unconscious with no network signal; the QR code itself should encode enough emergency-critical data (blood type, allergies, one emergency contact) to be useful even without connectivity, with the full profile requiring an authenticated lookup when signal is available.
- **Multi-language and voice-first support** — text-heavy UIs exclude lower-literacy users who are often a significant part of the donor pool in many target regions; SMS/USSD flows and voice prompts in local languages should be first-class, not an afterthought bolted on later.
- **Non-monetary donor recognition** — badges, public (opt-in) leaderboards, or certificates tied to the ranking system give donors a reason to stay active without resembling paid incentivization, which keeps this compliant with most countries' blood-donation regulations.
- **Institutional API access** — for larger hospital networks or national blood transfusion services that want to integrate LifeLine data into their own existing systems rather than adopting a new standalone dashboard, a well-documented API lowers the adoption barrier described as a risk in Section 9.

### 13.6 Landing Page — Role Selection

The landing page routes to three roles, but they should not carry equal visual weight — the emergency path needs to win the user's attention immediately, since this is the one scenario where hesitation has real cost:

1. **"I need blood now" (requester/emergency)** — the dominant, highest-contrast call to action on the screen (e.g., a large red button above the fold). Tapping it goes straight into the 3-tap emergency request flow from Section 13.1, with no role-comparison friction beforehand.
2. **"I want to donate"** — the donor path: registration into the matchable pool, or login for returning donors to update availability.
3. **"I'm a blood bank / hospital"** — routes to the lightweight institutional claim flow (Section 13.1), separated from the two consumer paths since its needs (verification, inventory posting) are different enough to warrant its own space rather than being squeezed into a shared UI.

**Design principle:** the emergency path should never be gated behind an account, a role explanation screen, or equal-sized buttons next to the donor/institution options — someone opening the app in a crisis shouldn't have to think about which button applies to them. The donor and blood bank paths can be lower-contrast, secondary actions, since those users are acting with time to spare.

## 14. Open Questions

- Which single city/country is the Phase 0 validation market, and is there already a blood bank relationship to start from?
- What's the legal position on ranking/incentivizing donors in that first market — does it risk resembling paid donation?
- Should the Emergency Health ID be sold direct-to-consumer, or primarily through institutional bulk subscriptions (schools, employers) as the faster path to scale?
- What's the minimum viable notification architecture for Phase 0 — full SMS/USSD build, or manual WhatsApp-based matching to prove demand before investing in infrastructure?

---
*This is a living document — architecture and regulatory sections in particular should be revisited as soon as a specific launch country and blood bank partner are identified.*

---

## 15. Project Plan & Build Status

LifeLine is being built as a **two-track project**. **Track A** is a runnable demo (Rust `actix-web` backend + static web frontend) to pitch Lagos healthcare providers and secure a partner LOI. **Track B** is the production PRD stack (Tauri 2 + Rust backend + Postgres/PostGIS, shared crate). The demo reuses the planned data model and UI so it ports into Tauri later; only the backend swaps from in-memory mocks to Rust/PostGIS + real per-region providers.

**Caching:** donor availability + ranking are cached in Redis when a server is reachable (PRD §13.3), invalidated on write (register/verify). If no Redis server is available the app degrades gracefully to the in-memory store, so `make dev` always runs. Set `REDIS_URL` to override the default `redis://127.0.0.1:6379/`.

### Case study
**Launch market = Lagos State, Nigeria** (resolves the market-selection Open Question). Regulatory context to honor: **NDPA 2023 / NDPC** for health data, **National Blood Service Commission (NBSC)** + **Lagos State Blood Transfusion Service (LSBTS)** for blood operations, and **voluntary non-remunerated donation (VNRBD)** — the ranking system must not resemble paid incentivization (confirm exact line with a Nigerian health-law advisor). *Verify statutory specifics with counsel before any real data handling.*

### How to run the demo
- `cargo run` → backend (actix-web) on http://127.0.0.1:8080, serving the Leptos WASM frontend built into `frontend/dist/` (run `cd frontend && trunk build` first).
- No database or external API required; data is simulated Lagos donors (`src/seed.rs`).
- `cargo test` → runs the blood-type compatibility matrix **unit + property tests** (the safety-critical path).

### Repo layout
- `src/` — Rust actix-web backend: `blood_type.rs` (hardcoded compatibility matrix + tests), `models.rs`, `matching.rs` (haversine + ranking + geofence auto-expand), `notification.rs` (mock idempotent dispatch + dead-letter + escalation), `handlers.rs`, `store.rs`, `seed.rs`, `main.rs`.
- `frontend/` — Leptos 0.7 **CSR (WASM)** SPA (`src/main.rs`), built by `trunk` into `frontend/dist/`, which the actix backend serves. Covers all flows; verified-vs-self-reported badges throughout.
- `Cargo.toml` (root) — actix-web, serde, uuid, chrono; `proptest` (dev). `frontend/Cargo.toml` — leptos (csr), gloo-net, wasm-bindgen.

### Build order (demo)
1. `cd frontend && trunk build` → compiles the Leptos UI to WASM in `frontend/dist/`.
2. `cargo run` (repo root) → starts actix-web on http://127.0.0.1:8080, serving the built `frontend/dist/`.
- One-time setup: `rustup target add wasm32-unknown-unknown` and `cargo install trunk`.

### Build status (update as tasks complete)
| # | Task | Track | Status |
|---|------|-------|--------|
| 1 | Scaffold actix-web backend + static serving | A | ✅ done |
| 2 | Blood-type compatibility matrix + property tests | A/B | ✅ done |
| 3 | Emergency request flow (≤3 taps, no account) | A | ✅ done |
| 4 | Donor registration + matchable pool | A | ✅ done |
| 5 | Institution portal (claim, post need, verify) | A | ✅ done |
| 6 | Emergency Health ID + tiered visibility | A | ✅ done |
| 7 | Matching/ranking + geofence auto-expand | A | ✅ done |
| 8 | Notification mock (idempotent + DLQ + escalation) | A | ✅ done |
| 9 | Frontend SPA (all flows, verified-vs-self UI) | A | ✅ done |
| 10 | Demo script / guided scenario for Lagos providers | A | ✅ done |
| 11 | Tauri 2 + Rust backend scaffold | B | ✅ done |
| 12 | Postgres + PostGIS geo-matching (replace in-memory) | B | ✅ done |
| 13 | Shared-types crate (client ↔ server) | B | ✅ done |
| 14 | Real per-region SMS/USSD/push + Google Maps (replace mocks) | B | ✅ done |
| 15 | NDPA/NDPC + NBSC/LSBTS compliance pass + ranking legal review | A/B | 🔄 in-progress |
| 16 | Redis cache for donor availability/ranking (hot path, invalidate on write) | A/B | ✅ done |
| 17 | Resume note (2026-07-19): Track A demo complete (#10). Tauri 2 scaffold (#11) builds clean. Postgres+PostGIS (#12) compiles (`--features postgres`). Shared-types (#13) done — `lifeline-types` is the single source of truth; `cargo test --workspace` runs the matrix tests. Real per-region providers (#14) done: `Notifier`/`DistanceProvider` traits with `MockNotifier`+`HaversineProvider` defaults and real impls behind the `providers` feature (Africa's Talking/Twilio SMS, FCM push, Vonage-aware USSD, Google Distance Matrix for the shortlist); selected from env at startup, so the demo still runs with zero config. Both `cargo build` and `cargo build --features providers` compile; default flow smoke-tested. |
| 18 | Resume note (2026-07-19, compliance pass): #15 code portion done. Added NDPA/NDPC compliance surfaces in `src/compliance.rs` + `src/store.rs` + `shared-types/src/models.rs`: versioned `Consent` (scoped, withdrawable) recorded at every registration/request and persisted to Postgres (`002_compliance.sql`); data-subject rights endpoints — access/portability `GET /api/me`, rectification `PUT /api/me`, erasure `DELETE /api/me`, consent withdrawal `POST /api/consent/withdraw`; fully access-logged Health ID store (`GET /api/healthid/{phone}/audit`, every read recorded); retention sweep `POST /api/admin/sweep` that anonymizes request PII past `DATA_RETENTION_DAYS`; privacy notice at `GET /api/privacy`. Matching now skips donors who withdrew consent. Redis cache (#16) is now genuinely wired read-through/write-through (was dead code). `cargo test --workspace` = 15 tests green; default + `--features postgres` + `--features providers` all build. **OPEN / NOT CODE:** the *ranking legal review* half of #15 (confirm the reputation/ranking system does not constitute paid incentivization under Nigeria's VNRBD rules) still requires a Nigerian health-law advisor — cannot be closed by engineering. |
| 19 | HTTP integration tests for the safety-critical matching/notification/compliance paths (route table shared via `handlers::register_routes`) | A/B | ✅ done |
| 20 | Resume note (2026-07-20): engineering roadmap (#1–#16) verified green — `cargo test --workspace` = 21 tests (13 backend + 8 matrix). Added an HTTP integration-test module (`src/main.rs` `integration_tests`, 4 tests) that drives the *live* actix route table end-to-end: emergency matching without geofence expansion, geofence auto-expand when no donor is nearby (PRD §13.2), consent-withdrawal skip (NDPA §32), and data-subject export+erasure over HTTP. Route registration was extracted into `handlers::register_routes` so the test harness and the running server use one table (no drift). Added `actix-http` dev-dependency for the test bounds. Both `cargo build` and `cargo test --workspace` pass; default + `--features postgres` + `--features providers` build (note: integration tests run on the default in-memory store). **Still open:** #15 ranking legal review (counsel, not code). Natural next engineering steps if desired: a CI workflow running `cargo test --workspace` + `trunk build`, or the donor response/acceptance loop wired through to live request status in the UI. |

Status: ✅ done · 🔄 in-progress · ☐ pending. **Future sessions:** read this section, take the next ☐ task, flip it to 🔄 when starting and ✅ on completion, and append a one-line resume note so work continues mid-stream.
