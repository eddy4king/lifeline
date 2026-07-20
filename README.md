# LifeLine — Lagos Emergency Blood-Matching Demo

A runnable demo of **LifeLine**: real-time emergency blood matching + a paid Emergency
Health ID subscription. This repo is the **Track A demo** built to pitch Lagos healthcare
providers and secure a partner LOI. The full product/architecture spec lives in
[`blood-donor-prd (1).md`](./blood-donor-prd%20(1).md) (see §15 for the living project plan).

**Case study:** Lagos State, Nigeria. All data is simulated.

## Stack
- **Backend:** Rust [`actix-web`](https://actix.rs/) (`src/`), in-memory store, mocked notifications/maps.
- **Frontend:** [Leptos 0.7](https://leptos.dev/) compiled to WASM via [`trunk`](https://trunkrs.dev/) (`frontend/`), served from `frontend/dist/`.
- **Shared model:** [`lifeline-types`](./shared-types) (`shared-types/`) is the single source of truth for the data model (`BloodType` + the hardcoded compatibility matrix, `Donor`, `BloodRequest`, `HealthId`, …). The backend re-exports it; the Tauri client and WASM frontend also depend on it so the model can't drift (PRD §15 #13).
- **Safety-critical logic:** hardcoded ABO/Rh compatibility matrix with unit + property tests (`shared-types/src/blood_type.rs`).

## One-time setup
```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
```

## Run
```bash
make dev        # builds the Leptos frontend, then starts the backend
```
Then open <http://127.0.0.1:8080>.

Or manually:
```bash
cd frontend && trunk build   # compile UI → frontend/dist (re-run after editing frontend/)
cargo run                    # start backend on :8080 (recompiles only the backend)
```

## Other targets
```bash
make frontend   # build only the WASM frontend
make test       # blood-type compatibility matrix unit + property tests
make build      # build backend (release) + frontend
make clean      # remove build artifacts
```

## Live Google Map (optional)

The frontend map UI (`frontend/src/map.rs`) runs without a key — it shows a
"map disabled" placeholder. To show the live Google Map:

1. Put your key in **`frontend/config.js`** as `window.LIFELINE_GMAPS_KEY = "…";`
   (no code edit, no rebuild — `config.js` is a static asset; you can also drop
   the key straight into `frontend/dist/config.js` and just reload).
2. Rebuild the UI so the key is copied into `dist/`: `cd frontend && trunk build`.

For backend travel-distance accuracy, the Google Distance Matrix provider is behind
the `providers` feature and selected with `LIFELINE_PROVIDERS=real` + `GOOGLE_MAPS_API_KEY`
(see above). Without it, matching uses free haversine distance.

## Track B — Postgres + PostGIS (real geo-matching)

The demo's in-memory store is the default. To run the production-style store with
**PostGIS** first-pass geo-filtering (`ST_DWithin`, see PRD §13.4), build with the
`postgres` feature and point it at a PostGIS database:

```bash
docker compose up -d postgis          # starts Postgres 15 + PostGIS 3.4
DATABASE_URL=postgres://postgres:postgres@localhost:5432/lifeline \
  cargo run --features postgres        # applies migrations, then runs
```

On startup the app runs `migrations/001_init.sql` (creates the `postgis` extension, the
`donors`/`institutions`/`requests`/`health_ids` tables with a `geography(Point,4326)`
column + GiST index) and seeds simulated Lagos data if empty. The first-pass candidate
filter is done in SQL (`ST_DWithin` by radius in meters); blood-type compatibility,
ranking, and geofence auto-expand happen in Rust (`src/matching.rs`). If the DB is
unreachable the app degrades to the in-memory store, so it always runs.

See `src/store_pg.rs` for the store implementation and `make run-pg` / `make pg-up` /
`make pg-down` for convenience targets.

## What's included (all flows, mocked)
- **Emergency request** — no account, ≤3 taps; returns ranked, distance-sorted matches with verified-vs-self-reported badges and live status.
- **Donor registration** — joins the matchable pool.
- **Institution portal** — claim a blood bank, post a need, verify donors.
- **Emergency Health ID** — subscribe; tiered lookup (public = blood type + contact only; full = authenticated).
- **Matching** — compatibility + haversine proximity + ranking; geofence auto-expands when no donor is nearby.
- **Notifications** — idempotent dispatch with dead-letter queue and channel escalation (SMS is a first-class fallback). Pluggable transports: the demo `MockNotifier` is the default; real per-region providers (Africa's Talking / Twilio SMS, FCM push, Vonage-aware USSD) are behind the `providers` feature.
- **Maps** — first-pass matching is cheap haversine (or PostGIS `ST_DWithin`); real travel distance via Google Distance Matrix is consulted only for the shortlisted few (PRD §13.4 cost control), behind the `providers` feature.

## Data protection & compliance (NDPA 2023 / NDPC)

Nigeria's Data Protection Act 2023 treats health data as special-category personal data. The
demo implements the accountability + data-subject-rights surfaces a regulator expects (PRD §15):

- **Consent** is captured (versioned, scoped, withdrawable) at every registration/request and
  persisted with each record (`Donor`/`Requester`/`Institution`/`HealthId`). Matching skips any
  donor who has withdrawn matching consent.
- **Privacy notice** — `GET /api/privacy` (version, purposes, legal basis, retention, residency).
- **Data-subject rights** (all keyed by phone):
  - Access & portability — `GET /api/me?phone=…`
  - Rectification — `PUT /api/me`
  - Erasure / right to be forgotten — `DELETE /api/me?phone=…` (removes donor/requester/Health ID
    records and anonymizes the subject's request PII)
  - Consent withdrawal — `POST /api/consent/withdraw`
- **Health ID access log** — every read of an Emergency Health ID is recorded (who, when, why,
  full vs limited); `GET /api/healthid/{phone}/audit`.
- **Retention** — `POST /api/admin/sweep` anonymizes request PII older than `DATA_RETENTION_DAYS`
  (365). Consent + audit are stored in Postgres behind the `postgres` feature (`migrations/002_compliance.sql`).

> Note: the *ranking legal review* (confirming the reputation system does not constitute paid
> incentivization under Nigeria's VNRBD rules) is a counsel task, not an engineering one — see PRD §15.

## Constraints honored
Blood-type compatibility is the most safety-critical code (hardcoded matrix + property tests);
three separate account types; emergency path requires no account; self-reported vs lab-verified
must be visually distinct; offline-first; NDPA/NDPC + NBSC context for Lagos. See the PRD for the
full list.

## Status
Demo (Track A) is functional. Track B (Tauri 2 + Postgres/PostGIS, shared-types crate, real
per-region providers) is in progress — see PRD §15.

### Track B — desktop app (Tauri 2)

The repo also scaffolds a Tauri 2 desktop client that wraps the same actix-web backend
(served as a sidecar in release, `beforeDevCommand` in dev) and the Leptos UI.

```bash
make sidecar     # build release backend + place it as the Tauri sidecar binary
make tauri-dev   # run the desktop app in dev (backend on :8080, UI in a webview)
make tauri       # build the bundled desktop app (needs the Tauri CLI: `npm install -g @tauri-apps/cli@2`, or `cargo install tauri-cli`)
```

The Tauri app lives in `src-tauri/`; config in `src-tauri/tauri.conf.json`. The webview loads
`http://localhost:8080` so the relative `/api` calls hit the embedded backend on the same
origin. See `scripts/prepare-sidecar.sh` for how the sidecar binary is produced.

### Real per-region providers (SMS/USSD/push + Google Maps)

By default the app runs fully mocked (no external calls, no keys). To use live providers,
build with the `providers` feature and set `LIFELINE_PROVIDERS=real` plus the relevant
secrets. The `Notifier`/`DistanceProvider` traits live in `src/notification.rs` / `src/maps.rs`;
the backend selects the mock or real implementation at startup from the environment, so the
demo always runs.

```bash
# SMS (Africa's Talking preferred for NG, Twilio fallback), FCM push, Google Maps:
export LIFELINE_PROVIDERS=real
export AFRICAS_TALKING_USERNAME=... AFRICAS_TALKING_API_KEY=...
export TWILIO_ACCOUNT_SID=... TWILIO_AUTH_TOKEN=... TWILIO_FROM=...
export FCM_SERVER_KEY=...
export GOOGLE_MAPS_API_KEY=...
cargo run --features providers
```

Idempotency, dead-lettering and channel escalation are handled by `Dispatcher` regardless of
transport, so a failed real send still escalates to the next channel (SMS is the offline-first
fallback). See PRD §13.3.

# lifeline
