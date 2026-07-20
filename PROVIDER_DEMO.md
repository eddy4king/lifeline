# LifeLine — Provider Demo Script (Lagos)

A guided walkthrough for pitching **LifeLine** to Lagos blood banks / hospitals
(e.g. LUTH, LASUTH, Lagos State Blood Transfusion Service). Goal: secure a pilot
LOI. The demo runs locally — see `README.md` (`make dev`, open http://127.0.0.1:8080).

> All data in the demo is **simulated Lagos data**. Notifications and maps are mocked.
> The point is to show the *flow and trust model*, not a live production system.

## The story we tell (30 seconds)
"A family at LUTH needs O+ now. Today they make calls and hope. With LifeLine they
open the app, tap three times, and verified nearby donors are alerted in seconds —
with the donor's blood type confirmed by a partner lab, not self-reported."

## Guided scenario (≈8–10 min)

### 1. Emergency request — "I need blood now" (the hero flow)
- Click **I need blood now** (the red button — deliberately dominant).
- Fill: phone, **O+**, units 2, hospital **LUTH**. Submit.
- **Show:** ranked matches appear instantly with (a) distance in km, (b) a
  **Lab-verified / Endorsed vs Self-reported** badge on every donor, (c) ranking score.
- Click **View live status** → "N notified, M accepted."
- *Talking point:* no account, ≤3 taps / 30 seconds; median time-to-match is the core metric.

### 2. Donor registration — supply side
- Click **I want to donate** → register a donor (phone, blood type, city, location).
- *Talking point:* progressive disclosure — minimal fields to enter the matchable pool;
  verification and exact location are nudged later.

### 3. Institution portal — the partner's view
- Click **I'm a blood bank / hospital** → **Claim your blood bank** (name, license no.).
- **Post a need** (blood type, units, hospital) → see it broadcast and matched.
- **Verify a donor** → upgrade a donor to **Lab-verified / Endorsed**.
- *Talking point:* verification tiers are *your* lever — the partner elevates trust,
  which is the whole premise. Unverified-only would collapse credibility.

### 4. Emergency Health ID — the funding model
- Create a Health ID (blood type, allergies, contact). Then **Look up** as a responder.
- Toggle **Public tier** vs **Full (authenticated)**: public shows *only* blood type +
  emergency contact; full needs authentication.
- *Talking point:* free matching drives adoption; the subscription funds the platform.
  Health data is segregated and access-logged (regulators ask for that log first).

## Objection handling
- **"Isn't paid donation illegal?"** — Yes, and we stay non-commercial. Ranking rewards
  reliability/verification, not payment; we avoid any resemblance to incentivization
  (legal review pending — see PRD §15 #15).
- **"Will alerts actually arrive?"** — SMS/USSD is a **first-class fallback**, not an
  afterthought; escalation goes Push → SMS → flash-call → IVR. Demo mocks this; the
  architecture is provider-per-region.
- **"What about data law?"** — NDPA/NDPC compliance; geo-sharded by country from day one
  (data residency). Health ID store is separate + access-logged.
- **"Why not just WhatsApp?"** — fine for validation, but it doesn't scale, verify, or
  give live status. LifeLine adds trust + speed + auditability.

## Ask / next step
Close with the LOI: a Lagos pilot — seed the donor list from the partner's existing
donors, run real matches for one hospital, measure median time-to-match. This unlocks
Phase 1 (production build) and the compliance work.

## Environment notes for the presenter
- Run `make dev` from the repo root; open the printed URL.
- If a Redis server is running, donor availability/ranking are cached (PRD §13.3);
  without it the demo still works (graceful degradation).
- To reset simulated data, restart the server.
