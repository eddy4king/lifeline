# LifeLine — Demo Script & Guided Scenario (Lagos)

> **Audience:** Lagos healthcare providers (blood banks, hospitals, LSBTS) to secure a
> partner LOI. **Everything here is simulated** — no real PII, no real donors, no live SMS.
> The goal is to show the *flow* and the *safety properties*, not production data.

---

## 0. Before the meeting (5 min setup)

One-time tooling (already done if you built before):

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
```

Start the demo (builds the WASM UI, then starts the backend):

```bash
make dev
```

Open <http://127.0.0.1:8080>. Keep a terminal with `curl` ready for the API walkthrough
below — it doubles as proof the logic is real, not a slideshow.

**If you only have the UI:** every scenario below has a UI equivalent; the `curl` blocks are
optional "show the engine" moments. If you want the backend only:

```bash
cargo run        # backend on :8080, serves the already-built frontend/dist
```

Reset note: the store is in-memory and seeds fresh on every restart, so `Ctrl-C` + `make dev`
resets all demo state. Do that between practice runs.

---

## 1. The 30-second pitch (say this first)

> "A mother in Surulere needs O+ in 20 minutes. Today she posts to WhatsApp and prays.
> With LifeLine she taps **three times, no account**, and within seconds the three nearest
> *compatible, available, verified* donors are notified and she watches responses arrive live.
> Free matching drives adoption; a ₦100/month Emergency Health ID funds the platform.
> Blood donation stays non-commercial — the ranking rewards reliability, never payment."

Then show Scenario A.

---

## 2. Scenario A — Emergency request (≤3 taps, NO account) ⭐ the hero moment

**UI:** Land on the home screen → tap **"I Need Blood"** → pick blood type + units, hospital
auto-fills location, tap **"Find Donors"**. That's the ≤3 taps. No signup wall.

**API (same flow, behind the curtain):** an O+ request at LUTH, Idi-Araba:

```bash
curl -s -X POST http://127.0.0.1:8080/api/emergency \
  -H 'Content-Type: application/json' \
  -d '{
    "requester_phone": "+234801000001",
    "blood_type": "O+",
    "units": 2,
    "hospital": "LUTH (Idi-Araba)",
    "lat": 6.5170, "lng": 3.3670,
    "urgency": "Critical"
  }' | python3 -m json.tool
```

**What to point at in the response:**

- `"notified": N` — how many donors were alerted (idempotent, mocked).
- `"geofence_expanded": false` — matched inside the 5 km first-pass ring (good case).
- `"matches"` — ranked list, **sorted by reliability score then distance**. Each match shows
  a **verification badge**: `LabVerified` / `Endorsed` / `PhoneVerified` / `Unverified`
  (self-reported). *This is the compliance-safe visual distinction the PRD mandates.*
- Blood-type compatibility here is the **hardcoded, unit+property-tested matrix** —
  `cargo test` proves O+ only matches O+/A+/B+/AB+ donors (never A− or B−). A wrong match is a
  medical incident, not a bug, so it is not ad-hoc code.

Live status — requester view ("3 notified, 1 accepted, ETA 15 min"):

```bash
curl -s http://127.0.0.1:8080/api/request/<REQUEST_ID> | python3 -m json.tool
```

A donor accepts (this is what flips the requester's status board):

```bash
curl -s -X POST http://127.0.0.1:8080/api/request/respond \
  -H 'Content-Type: application/json' \
  -d '{"request_id":"<REQUEST_ID>","donor_id":"donor-001","accepted":true}' \
  | python3 -m json.tool
```

---

## 3. Scenario B — Geofence auto-expand (the "no donor nearby" safety net)

Request a rare type from a remote spot so the 5 km ring is empty, forcing the auto-expand:

```bash
curl -s -X POST http://127.0.0.1:8080/api/emergency \
  -H 'Content-Type: application/json' \
  -d '{
    "requester_phone": "+234801000002",
    "blood_type": "AB-",
    "units": 1,
    "hospital": "Remote clinic, Epe",
    "lat": 6.5900, "lng": 3.9700,
    "urgency": "Urgent"
  }' | python3 -m json.tool
```

**Point at:** `"geofence_expanded": true` — no compatible donor within 5 km, so the system
**re-broadcasts city-wide** (PRD §13.2) and flags it. The requester is never left with a silent
failure; the fallback tier escalates reach instead of giving up.

---

## 4. Scenario C — Donor registration (joins the matchable pool)

**UI:** "Become a Donor" → phone + blood type + location → join. New donors enter as
`Unverified` (self-reported) by design.

**API:**

```bash
curl -s -X POST http://127.0.0.1:8080/api/donor \
  -H 'Content-Type: application/json' \
  -d '{
    "phone": "+234809000777",
    "blood_type": "O+",
    "city": "Yaba",
    "lat": 6.5150, "lng": 3.3750
  }' | python3 -m json.tool
```

Then list the pool:

```bash
curl -s http://127.0.0.1:8080/api/donors | python3 -m json.tool
```

**Point at:** fresh donors are `Unverified` and visually marked as *self-reported* everywhere;
verification tiers (`PhoneVerified` → `LabVerified` → `Endorsed`) are earned, never bought —
this is how we stay on the right side of VNRBD / non-commercial rules.

---

## 5. Scenario D — Institution portal (claim, post need, verify)

A blood bank claims its node, posts a need, and verifies a donor — the trust loop.

Claim LUTH's already-seeded node:

```bash
curl -s -X POST http://127.0.0.1:8080/api/institution \
  -H 'Content-Type: application/json' \
  -d '{"name":"LUTH Blood Bank","license_number":"LB/2019/0042","lat":6.5170,"lng":3.3670}' \
  | python3 -m json.tool
```

List institutions (shows seeded LUTH + LSBTS nodes, `verified:false` until vetted):

```bash
curl -s http://127.0.0.1:8080/api/institutions | python3 -m json.tool
```

Post an institutional need (same matching engine as a person's request):

```bash
curl -s -X POST http://127.0.0.1:8080/api/institution/inst-luth/need \
  -H 'Content-Type: application/json' \
  -d '{"blood_type":"O-","units":3,"hospital":"LUTH","lat":6.5170,"lng":3.3670,"urgency":"Critical"}' \
  | python3 -m json.tool
```

Verify a donor up a tier (a real blood bank vouching):

```bash
curl -s -X POST http://127.0.0.1:8080/api/donor/verify \
  -H 'Content-Type: application/json' \
  -d '{"donor_id":"donor-003","tier":"LabVerified"}' | python3 -m json.tool
```

**Point at:** institutions and donors are *separate account types*; verification is a controlled,
audit-friendly action — exactly what NBSC/LSBTS will want to see.

---

## 6. Scenario E — Emergency Health ID (the paid tier that funds the platform)

Subscribe, then show the **tiered lookup** a first responder would use:

Create:

```bash
curl -s -X POST http://127.0.0.1:8080/api/healthid \
  -H 'Content-Type: application/json' \
  -d '{
    "subscriber_phone":"+234809000777",
    "blood_type":"O+",
    "allergies":["penicillin"],
    "conditions":["sickle cell trait"],
    "medications":["folic acid"],
    "emergency_contact":"+234809000999",
    "organ_donor":true
  }' | python3 -m json.tool
```

Public lookup (any responder, by phone — **blood type + emergency contact only**):

```bash
curl -s http://127.0.0.1:8080/api/healthid/+234809000777 | python3 -m json.tool
```

Full lookup (authenticated clinician — returns allergies/conditions/meds):

```bash
curl -s "http://127.0.0.1:8080/api/healthid/+234809000777?full=true" | python3 -m json.tool
```

**Point at:** minimal emergency-relevant data, **tiered visibility** (public vs authenticated),
stored encrypted and logically separate from the matching data — the access-logged Health-ID
store regulators ask for first.

---

## 7. Talking points for the provider Q&A

| Provider concern | Where the demo answers it |
|---|---|
| "Will it match the wrong blood type?" | Hardcoded compatibility matrix + `cargo test` (8 unit/property tests). See Scenario A. |
| "How fast, really?" | Emergency path = no account, ≤3 taps, sub-second match (Scenario A). |
| "What if no donor is close?" | Geofence auto-expands city-wide, flagged (Scenario B). |
| "Is donor quality trustworthy?" | Verification tiers, visually distinct; never paid (VNRBD-safe) (Scenarios C/D). |
| "How is patient data protected?" | Tiered Health ID, encrypted, separate access-logged store (Scenario E); NDPA/NDPC + NBSC/LSBTS framing. |
| "Is it just an app for rich users?" | Offline-first by design: SMS/USSD is a first-class fallback channel (mocked now, real in Track B). |
| "What's the business model?" | Free matching drives adoption; ₦100/mo Health ID funds it. Blood itself never monetized. |

---

## 8. The "what's next" slide (Track B)

Be explicit this is a demo: Track B replaces mocks with the production stack —
Tauri 2 desktop/mobile clients, Rust backend + **Postgres/PostGIS** for real geo-matching, a
shared-types crate so the client/server model can't drift, and **real per-region
SMS/USSD/push + Google Distance Matrix** (called only on the shortlisted few, for cost control).
The demo's data model and UI port directly; only the backend swaps.

**Ask for the meeting:** a partner LOI (data, a verification channel via their lab, or a pilot
site) to unlock Track B for Lagos.
