//! Postgres + PostGIS-backed store (feature `postgres`).
//! PostGIS performs the cheap first-pass geo filter (ST_DWithin); the Rust
//! `matching` module then applies blood-type compatibility + ranking + geofence
//! expansion. See PRD §13.4 (cost control).
use crate::blood_type::BloodType;
use crate::matching::{find_matches, MatchCandidate};
use crate::models::*;
use crate::seed;
use sqlx::postgres::PgPool;
use sqlx::Row;

fn bt(s: &str) -> BloodType {
    BloodType::from_str(s).unwrap_or(BloodType::ONeg)
}
fn vt(s: &str) -> VerificationTier {
    match s {
        "PhoneVerified" => VerificationTier::PhoneVerified,
        "LabVerified" => VerificationTier::LabVerified,
        "Endorsed" => VerificationTier::Endorsed,
        _ => VerificationTier::Unverified,
    }
}
fn avail(s: &str) -> Availability {
    if s == "EligibleNow" {
        Availability::EligibleNow
    } else {
        Availability::IneligibleUntil
    }
}
fn urgency(s: &str) -> Urgency {
    match s {
        "Critical" => Urgency::Critical,
        "Standard" => Urgency::Standard,
        _ => Urgency::Urgent,
    }
}
fn status(s: &str) -> RequestStatus {
    match s {
        "Matched" => RequestStatus::Matched,
        "Fulfilled" => RequestStatus::Fulfilled,
        "Expired" => RequestStatus::Expired,
        _ => RequestStatus::Open,
    }
}

pub struct PgStore {
    pub pool: PgPool,
}

impl PgStore {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create tables (PostGIS) and seed simulated Lagos data if empty.
    /// Safe to call on every startup: schema uses `IF NOT EXISTS`, seed is gated on counts.
    pub async fn init(&self) -> anyhow::Result<()> {
        sqlx::migrate!("./migrations").run(&self.pool).await?;
        self.seed_if_empty().await?;
        Ok(())
    }

    pub async fn seed_if_empty(&self) -> anyhow::Result<()> {
        let dcount: i64 = sqlx::query_scalar("SELECT count(*) FROM donors")
            .fetch_one(&self.pool)
            .await?;
        if dcount == 0 {
            for d in seed::seed_donors() {
                self.insert_donor(&d).await?;
            }
        }
        let icount: i64 = sqlx::query_scalar("SELECT count(*) FROM institutions")
            .fetch_one(&self.pool)
            .await?;
        if icount == 0 {
            for i in seed::seed_institutions() {
                self.insert_institution(&i).await?;
            }
        }
        Ok(())
    }

    async fn insert_donor(&self, d: &Donor) -> anyhow::Result<()> {
        sqlx::query(
            "INSERT INTO donors (id, phone, blood_type, city, lat, lng, geog, verification, availability, eligible_from, ranking_score, donation_count, consent)
             VALUES ($1,$2,$3,$4,$5,$6, ST_SetSRID(ST_MakePoint($7,$8),4326)::geography, $9,$10,$11,$12,$13,$14)
             ON CONFLICT (id) DO NOTHING",
        )
        .bind(&d.id)
        .bind(&d.phone)
        .bind(d.blood_type.to_string())
        .bind(&d.city)
        .bind(d.lat)
        .bind(d.lng)
        .bind(d.lng)
        .bind(d.lat)
        .bind(d.verification.to_string())
        .bind(d.availability.to_string())
        .bind(d.eligible_from)
        .bind(d.ranking_score)
        .bind(d.donation_count as i32)
        .bind(serde_json::to_value(&d.consent).unwrap())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn insert_institution(&self, i: &Institution) -> anyhow::Result<()> {
        sqlx::query(
            "INSERT INTO institutions (id, name, license_number, lat, lng, verified, ranking_score, consent)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8) ON CONFLICT (id) DO NOTHING",
        )
        .bind(&i.id)
        .bind(&i.name)
        .bind(&i.license_number)
        .bind(i.lat)
        .bind(i.lng)
        .bind(i.verified)
        .bind(i.ranking_score)
        .bind(serde_json::to_value(&i.consent).unwrap())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn list_donors(&self) -> anyhow::Result<Vec<Donor>> {
        let rows = sqlx::query(
            "SELECT id, phone, blood_type, city, lat, lng, verification, availability, eligible_from, ranking_score, donation_count, consent FROM donors",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.iter().map(row_to_donor).collect())
    }

    pub async fn register_donor(&self, d: &Donor) -> anyhow::Result<Donor> {
        self.insert_donor(d).await?;
        Ok(d.clone())
    }

    pub async fn verify_donor(&self, id: &str, tier: VerificationTier) -> anyhow::Result<Option<Donor>> {
        sqlx::query("UPDATE donors SET verification = $1 WHERE id = $2")
            .bind(tier.to_string())
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(self.donor_by_id(id).await?)
    }

    async fn donor_by_id(&self, id: &str) -> anyhow::Result<Option<Donor>> {
        let row = sqlx::query(
            "SELECT id, phone, blood_type, city, lat, lng, verification, availability, eligible_from, ranking_score, donation_count, consent FROM donors WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|r| row_to_donor(&r)))
    }

    pub async fn list_institutions(&self) -> anyhow::Result<Vec<Institution>> {
        let rows = sqlx::query("SELECT id, name, license_number, lat, lng, verified, ranking_score, consent FROM institutions")
            .fetch_all(&self.pool)
            .await?;
        Ok(rows.iter().map(row_to_institution).collect())
    }

    async fn candidates_within(&self, lat: f64, lng: f64, radius_m: f64) -> anyhow::Result<Vec<Donor>> {
        let rows = sqlx::query(
            "SELECT id, phone, blood_type, city, lat, lng, verification, availability, eligible_from, ranking_score, donation_count, consent
              FROM donors
              WHERE availability = 'EligibleNow'
                AND ST_DWithin(geog, ST_SetSRID(ST_MakePoint($1,$2),4326)::geography, $3)",
        )
        .bind(lng)
        .bind(lat)
        .bind(radius_m)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.iter().map(row_to_donor).collect())
    }

    /// First-pass PostGIS filter, then Rust compatibility + ranking + geofence expand.
    pub async fn find_matches(&self, req: &BloodRequest) -> anyhow::Result<(Vec<MatchCandidate>, bool)> {
        let near = self.candidates_within(req.lat, req.lng, req.geofence_km * 1000.0).await?;
        let (matches, expanded) = find_matches(req, &near);
        if !matches.is_empty() {
            return Ok((matches, expanded));
        }
        // Geofence auto-expand: widen to ~100 km (city/region scale).
        let all = self.candidates_within(req.lat, req.lng, 100_000.0).await?;
        let (expanded_matches, _) = find_matches(req, &all);
        Ok((expanded_matches, true))
    }

    pub async fn create_request(&self, req: &BloodRequest) -> anyhow::Result<()> {
        sqlx::query(
            "INSERT INTO requests (id, requester_phone, blood_type, units, hospital, lat, lng, urgency, status, geofence_km, notified_donor_ids, created_at)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12)",
        )
        .bind(&req.id)
        .bind(&req.requester_phone)
        .bind(req.blood_type.to_string())
        .bind(req.units as i32)
        .bind(&req.hospital)
        .bind(req.lat)
        .bind(req.lng)
        .bind(req.urgency.to_string())
        .bind(req.status.to_string())
        .bind(req.geofence_km)
        .bind(serde_json::to_value(&req.notified_donor_ids).unwrap())
        .bind(req.created_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn request_by_id(&self, id: &str) -> anyhow::Result<Option<BloodRequest>> {
        let row = sqlx::query(
            "SELECT id, requester_phone, blood_type, units, hospital, lat, lng, urgency, status, geofence_km, notified_donor_ids, created_at FROM requests WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|r| row_to_request(&r)))
    }

    pub async fn update_notified(&self, req: &BloodRequest) -> anyhow::Result<()> {
        sqlx::query("UPDATE requests SET status=$1, notified_donor_ids=$2 WHERE id=$3")
            .bind(req.status.to_string())
            .bind(serde_json::to_value(&req.notified_donor_ids).unwrap())
            .bind(&req.id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn create_health_id(&self, h: &HealthId) -> anyhow::Result<()> {
        sqlx::query(
            "INSERT INTO health_ids (id, subscriber_phone, blood_type, allergies, conditions, medications, emergency_contact, organ_donor, encrypted, consent)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10)
             ON CONFLICT (id) DO NOTHING",
        )
        .bind(&h.id)
        .bind(&h.subscriber_phone)
        .bind(h.blood_type.to_string())
        .bind(serde_json::to_value(&h.allergies).unwrap())
        .bind(serde_json::to_value(&h.conditions).unwrap())
        .bind(serde_json::to_value(&h.medications).unwrap())
        .bind(&h.emergency_contact)
        .bind(h.organ_donor)
        .bind(h.encrypted)
        .bind(serde_json::to_value(&h.consent).unwrap())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn record_audit(&self, e: &AuditEntry) -> anyhow::Result<()> {
        sqlx::query(
            "INSERT INTO access_audit (at, subject, accessor, reason, full_access, outcome)
             VALUES ($1,$2,$3,$4,$5,$6)",
        )
        .bind(e.at)
        .bind(&e.subject)
        .bind(&e.accessor)
        .bind(&e.reason)
        .bind(e.full_access)
        .bind(&e.outcome)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn health_id_by_phone(&self, phone: &str) -> anyhow::Result<Option<HealthId>> {
        let row = sqlx::query(
            "SELECT id, subscriber_phone, blood_type, allergies, conditions, medications, emergency_contact, organ_donor, encrypted FROM health_ids WHERE subscriber_phone=$1",
        )
        .bind(phone)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|r| HealthId {
            id: r.get("id"),
            subscriber_phone: r.get("subscriber_phone"),
            blood_type: bt(&r.get::<String, _>("blood_type")),
            allergies: serde_json::from_value(r.get::<serde_json::Value, _>("allergies")).unwrap_or_default(),
            conditions: serde_json::from_value(r.get::<serde_json::Value, _>("conditions")).unwrap_or_default(),
            medications: serde_json::from_value(r.get::<serde_json::Value, _>("medications")).unwrap_or_default(),
            emergency_contact: r.get("emergency_contact"),
            organ_donor: r.get("organ_donor"),
            encrypted: r.get("encrypted"),
            consent: r
                .try_get::<serde_json::Value, _>("consent")
                .ok()
                .and_then(|v| serde_json::from_value(v).ok())
                .unwrap_or_else(|| Consent::granted(vec![ConsentScope::HealthId])),
        }))
    }
}

fn row_to_donor(r: &sqlx::postgres::PgRow) -> Donor {
    Donor {
        id: r.get("id"),
        phone: r.get("phone"),
        blood_type: bt(&r.get::<String, _>("blood_type")),
        city: r.get("city"),
        lat: r.get("lat"),
        lng: r.get("lng"),
        verification: vt(&r.get::<String, _>("verification")),
        availability: avail(&r.get::<String, _>("availability")),
        eligible_from: r.get("eligible_from"),
        ranking_score: r.get("ranking_score"),
        donation_count: r.get::<i32, _>("donation_count") as u32,
        consent: r
            .try_get::<serde_json::Value, _>("consent")
            .ok()
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_else(|| Consent::granted(vec![ConsentScope::Matching])),
    }
}

fn row_to_institution(r: &sqlx::postgres::PgRow) -> Institution {
    Institution {
        id: r.get("id"),
        name: r.get("name"),
        license_number: r.get("license_number"),
        lat: r.get("lat"),
        lng: r.get("lng"),
        verified: r.get("verified"),
        ranking_score: r.get("ranking_score"),
        consent: r
            .try_get::<serde_json::Value, _>("consent")
            .ok()
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_else(|| Consent::granted(vec![ConsentScope::Matching])),
    }
}

fn row_to_request(r: &sqlx::postgres::PgRow) -> BloodRequest {
    BloodRequest {
        id: r.get("id"),
        requester_phone: r.get("requester_phone"),
        blood_type: bt(&r.get::<String, _>("blood_type")),
        units: r.get::<i32, _>("units") as u32,
        hospital: r.get("hospital"),
        lat: r.get("lat"),
        lng: r.get("lng"),
        urgency: urgency(&r.get::<String, _>("urgency")),
        status: status(&r.get::<String, _>("status")),
        created_at: r.get("created_at"),
        notified_donor_ids: serde_json::from_value(r.get::<serde_json::Value, _>("notified_donor_ids")).unwrap_or_default(),
        geofence_km: r.get("geofence_km"),
    }
}
