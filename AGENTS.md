# AGENTS.md

> This repo holds the LifeLine PRD (`blood-donor-prd (1).md`) **plus a runnable demo**: a Rust `actix-web` backend (`src/`) serving the Leptos WASM frontend built into `frontend/dist/`. Case study = **Lagos, Nigeria**. The PRD's §15 is the living project plan / build-status table — read it before resuming work.

## Source of truth
- Product, architecture, compliance, and **current build status** live in the PRD (`blood-donor-prd (1).md`, §15). Read it before proposing implementation.
- The PRD is a draft and is explicitly "living"; key open items (blood-bank partner, legal position on ranking) are unresolved. Treat specifics as planned, not finalized.

## Commands
- `cargo run` — start the demo backend (http://127.0.0.1:8080, serves `web/`). No DB/external API needed.
- `cargo test` — blood-type compatibility matrix unit + property tests (safety-critical).
- `cargo build` — compile the backend.

## Stack
- **Demo (exists now):** Rust `actix-web` backend (`src/`) + **Leptos 0.7 CSR/WASM** frontend (`frontend/`, built by `trunk` into `frontend/dist/`). In-memory store + optional **Redis** cache for donor availability/ranking (PRD §13.3, degrades gracefully); all notifications/maps mocked. See PRD §15 run commands.
- **Production (planned, per PRD §7 — not yet built):** Tauri 2.0 clients (Rust + webview), Rust backend, PostgreSQL + PostGIS for geo-matching, shared-types crate so the model can't drift. Notification layer pluggable per-region (SMS/USSD/push); SMS is a first-class fallback.

## Constraints to honor in any future implementation
- **Blood-type compatibility is the most safety-critical logic.** Build it as a hardcoded, unit-tested matrix (not ad hoc conditionals) with property-based tests over every donor/recipient combination. A wrong match is a medical incident, not a bug.
- **Three separate account types** — Donor, Requester ("I Need Blood"), Blood bank/Hospital — each with its own schema/permissions. One phone number may hold several, but do not merge them by default.
- **Emergency request path must require no account and ≤3 taps / 30 seconds.** Never gate it behind signup or role-selection screens.
- **Self-reported vs lab-verified blood type must be visually distinct** in every match UI.
- **Health-ID store** kept logically and physically separate from general data, fully access-logged (regulators will ask for this log first).
- **Offline-first:** SMS/USSD is a first-class interface for low-connectivity users, not an app-only afterthought.
- **Geo-shard by region/country from day one** — also satisfies per-country data-residency law (GDPR, NDPR, POPIA, DPDP, etc.).
- **Notification dispatch must be idempotent**; failed alerts go to a dead-letter queue and escalate to the next-ranked donor; geofence auto-expands when no donor responds.
- **Cost control:** use PostGIS for the first-pass candidate filter; call Google Distance Matrix API only on the shortlisted few (metered per call).

## Domain context (why the above matter)
- Product is **LifeLine**: free real-time emergency blood matching + a paid Emergency Health ID subscription. Free matching drives adoption; the subscription funds the platform.
- Blood donation must stay **non-commercial** under most national laws; the ranking system must avoid resembling paid incentivization.
- This is a **life-safety product**: notification delivery latency and match bugs carry real-world harm, not just UX cost. Weight testing toward the matching/notification path.
