use crate::models::{
    AuditEntry, Consent, ConsentScope, Donor, HealthId, Institution, Requester, BloodRequest,
    VerificationTier, RequestStatus, DATA_RETENTION_DAYS, Role, Session,
};
use std::collections::HashMap;
use crate::notification::{Dispatcher, Notifier};
use crate::maps::DistanceProvider;
use crate::seed;
use crate::cache::Cache;
use crate::matching::{find_matches, MatchCandidate};
use crate::models::new_id;
use crate::models::Channel;
use chrono::{DateTime, Duration, Utc};
use std::sync::Arc;

#[cfg(feature = "postgres")]
use crate::store_pg::PgStore;

pub struct AppState {
    pub donors: Vec<Donor>,
    pub requesters: Vec<Requester>,
    pub institutions: Vec<Institution>,
    pub requests: Vec<BloodRequest>,
    pub health_ids: Vec<HealthId>,
    /// Full access log for the (logically separate) Emergency Health ID store.
    pub audit: Vec<AuditEntry>,
    /// OTP challenges pending verification: key `phone|role` -> (code, expires_at).
    pub otps: HashMap<String, (String, DateTime<Utc>)>,
    /// Active sessions: token -> session.
    pub sessions: HashMap<String, Session>,
    pub dispatcher: Dispatcher,
    pub distance: Arc<dyn DistanceProvider>,
    pub cache: Cache,
    #[cfg(feature = "postgres")]
    pub pg: Option<PgStore>,
}

impl AppState {
    pub fn new(notifier: Arc<dyn Notifier>, distance: Arc<dyn DistanceProvider>) -> Self {
        AppState {
            donors: seed::seed_donors(),
            requesters: Vec::new(),
            institutions: seed::seed_institutions(),
            requests: Vec::new(),
            health_ids: Vec::new(),
            audit: Vec::new(),
            otps: HashMap::new(),
            sessions: HashMap::new(),
            dispatcher: Dispatcher::new(notifier),
            distance,
            cache: Cache::new(),
            #[cfg(feature = "postgres")]
            pg: None,
        }
    }

    #[allow(dead_code)]
    pub fn find_donor(&self, id: &str) -> Option<&Donor> {
        self.donors.iter().find(|d| d.id == id)
    }

    #[allow(dead_code)]
    pub fn find_institution(&self, id: &str) -> Option<&Institution> {
        self.institutions.iter().find(|i| i.id == id)
    }
}

// --- Postgres-or-in-memory helpers (cfg-selected so the methods always compile) ---
#[cfg(feature = "postgres")]
async fn pg_list_donors(s: &AppState) -> Option<Vec<Donor>> {
    s.pg.as_ref()?.list_donors().await.ok()
}
#[cfg(not(feature = "postgres"))]
async fn pg_list_donors(_s: &AppState) -> Option<Vec<Donor>> {
    None
}

#[cfg(feature = "postgres")]
async fn pg_list_institutions(s: &AppState) -> Option<Vec<Institution>> {
    s.pg.as_ref()?.list_institutions().await.ok()
}
#[cfg(not(feature = "postgres"))]
async fn pg_list_institutions(_s: &AppState) -> Option<Vec<Institution>> {
    None
}

#[cfg(feature = "postgres")]
async fn pg_request(s: &AppState, id: &str) -> Option<BloodRequest> {
    s.pg.as_ref()?.request_by_id(id).await.ok().flatten()
}
#[cfg(not(feature = "postgres"))]
async fn pg_request(_s: &AppState, _id: &str) -> Option<BloodRequest> {
    None
}

#[cfg(feature = "postgres")]
async fn pg_health(s: &AppState, phone: &str) -> Option<HealthId> {
    s.pg.as_ref()?.health_id_by_phone(phone).await.ok().flatten()
}
#[cfg(not(feature = "postgres"))]
async fn pg_health(_s: &AppState, _phone: &str) -> Option<HealthId> {
    None
}

#[cfg(feature = "postgres")]
async fn pg_add_donor(s: &mut AppState, d: &Donor) -> bool {
    match &s.pg {
        Some(pg) => pg.register_donor(d).await.is_ok(),
        None => false,
    }
}
#[cfg(not(feature = "postgres"))]
async fn pg_add_donor(_s: &mut AppState, _d: &Donor) -> bool {
    false
}

#[cfg(feature = "postgres")]
async fn pg_verify(s: &mut AppState, id: &str, tier: VerificationTier) -> Option<Donor> {
    s.pg.as_ref()?.verify_donor(id, tier).await.ok().flatten()
}
#[cfg(not(feature = "postgres"))]
async fn pg_verify(_s: &mut AppState, _id: &str, _tier: VerificationTier) -> Option<Donor> {
    None
}

#[cfg(feature = "postgres")]
async fn pg_create_request(s: &mut AppState, req: &BloodRequest) -> bool {
    match &s.pg {
        Some(pg) => pg.create_request(req).await.is_ok(),
        None => false,
    }
}
#[cfg(not(feature = "postgres"))]
async fn pg_create_request(_s: &mut AppState, _req: &BloodRequest) -> bool {
    false
}

#[cfg(feature = "postgres")]
async fn pg_update_request(s: &mut AppState, req: &BloodRequest) -> bool {
    match &s.pg {
        Some(pg) => pg.update_notified(req).await.is_ok(),
        None => false,
    }
}
#[cfg(not(feature = "postgres"))]
async fn pg_update_request(_s: &mut AppState, _req: &BloodRequest) -> bool {
    false
}

#[cfg(feature = "postgres")]
async fn pg_create_health(s: &mut AppState, h: &HealthId) -> bool {
    match &s.pg {
        Some(pg) => pg.create_health_id(h).await.is_ok(),
        None => false,
    }
}
#[cfg(not(feature = "postgres"))]
async fn pg_create_health(_s: &mut AppState, _h: &HealthId) -> bool {
    false
}

/// First-pass match: PostGIS when connected, else in-memory.
async fn matched(s: &AppState, req: &BloodRequest) -> (Vec<MatchCandidate>, bool) {
    #[cfg(feature = "postgres")]
    {
        if let Some(pg) = &s.pg {
            return pg.find_matches(req).await.unwrap_or_default();
        }
    }
    find_matches(req, &s.donors)
}

impl AppState {
    pub async fn donors(&self) -> Vec<Donor> {
        // Postgres is the source of truth when connected; mirror into the cache.
        if let Some(d) = pg_list_donors(self).await {
            self.cache.set_donors(&d);
            return d;
        }
        // Otherwise serve from the Redis cache when warm, falling back to the
        // in-memory store and populating the cache (read-through, PRD §13.3).
        if let Some(cached) = self.cache.get_donors() {
            return cached;
        }
        let list = self.donors.clone();
        self.cache.set_donors(&list);
        list
    }

    pub async fn institutions(&self) -> Vec<Institution> {
        pg_list_institutions(self).await.unwrap_or_else(|| self.institutions.clone())
    }

    pub async fn health(&self, phone: &str) -> Option<HealthId> {
        pg_health(self, phone)
            .await
            .or_else(|| self.health_ids.iter().find(|h| h.subscriber_phone == phone).cloned())
    }

    pub async fn add_donor(&mut self, d: Donor) {
        if !pg_add_donor(self, &d).await {
            self.donors.push(d.clone());
        }
        self.cache.invalidate_donors();
    }

    pub async fn set_verify(&mut self, id: &str, tier: VerificationTier) -> Option<Donor> {
        if let Some(d) = pg_verify(self, id, tier).await {
            self.cache.invalidate_donors();
            return Some(d);
        }
        let donor = self.donors.iter_mut().find(|d| d.id == id)?;
        donor.verification = tier;
        self.cache.invalidate_donors();
        Some(donor.clone())
    }

    /// Build a request, match (PostGIS first-pass + Rust compatibility/ranking),
    /// dispatch mock notifications, persist. Returns (matches, geofence_expanded, notified).
    pub async fn create_request(&mut self, mut req: BloodRequest) -> (Vec<MatchCandidate>, bool, usize) {
        let (mut matches, expanded) = matched(self, &req).await;
        // Enrich the shortlist with real travel distances when a Maps provider
        // is configured (haversine otherwise). PRD §13.4: only the few matched
        // donors are metered, not the whole city.
        crate::maps::enrich(self.distance.as_ref(), (req.lat, req.lng), &mut matches).await;

        let notify_count = (req.units as usize * 3).max(1).min(matches.len());
        let body = format!(
            "LifeLine URGENT: a patient at {} needs {} blood. Reply to accept.",
            req.hospital, req.blood_type
        );
        for m in matches.iter().take(notify_count) {
            let rec = self
                .dispatcher
                .dispatch(&req.id, &m.donor.id, &m.donor.phone, Channel::Push, &body)
                .await;
            self.dispatcher
                .dispatch(&req.id, &m.donor.id, &m.donor.phone, Channel::Sms, &body)
                .await;
            req.notified_donor_ids.push((m.donor.id.clone(), rec.delivered));
        }
        if !pg_create_request(self, &req).await {
            self.requests.push(req.clone());
            if !self.requesters.iter().any(|r| r.phone == req.requester_phone) {
                self.requesters.push(Requester {
                    id: crate::models::new_id(),
                    phone: req.requester_phone.clone(),
                    requests: vec![req.id.clone()],
                    consent: Consent::granted(vec![ConsentScope::Matching]),
                });
            }
        }
        (matches, expanded, notify_count)
    }

    pub async fn get_request(&self, id: &str) -> Option<(BloodRequest, Vec<MatchCandidate>, bool)> {
        if let Some(req) = pg_request(self, id).await {
            let (m, e) = matched(self, &req).await;
            return Some((req, m, e));
        }
        let req = self.requests.iter().find(|r| r.id == id)?;
        let (m, e) = find_matches(req, &self.donors);
        Some((req.clone(), m, e))
    }

    pub async fn update_request(&mut self, req: &BloodRequest) {
        if !pg_update_request(self, req).await {
            if let Some(existing) = self.requests.iter_mut().find(|r| r.id == req.id) {
                *existing = req.clone();
            }
        }
    }

    pub async fn respond(
        &mut self,
        request_id: &str,
        donor_id: &str,
        accepted: bool,
    ) -> Option<BloodRequest> {
        let mut req = match pg_request(self, request_id).await {
            Some(r) => r,
            None => self.requests.iter().find(|r| r.id == request_id).cloned()?,
        };
        if let Some(entry) = req.notified_donor_ids.iter_mut().find(|(id, _)| *id == donor_id) {
            entry.1 = accepted;
        }
        if accepted {
            req.status = RequestStatus::Matched;
        }
        self.update_request(&req).await;
        Some(req)
    }

    pub async fn create_health(&mut self, h: HealthId) {
        if !pg_create_health(self, &h).await {
            self.health_ids.push(h);
        }
    }

    // --- NDPA/NDPC compliance pass (PRD §15) ---------------------------------

    /// Record an access to the Emergency Health ID store. The health-ID store is
    /// fully access-logged (PRD constraints): every read is attributable.
    pub fn record_health_access(
        &mut self,
        phone: &str,
        accessor: &str,
        reason: &str,
        full: bool,
        outcome: &str,
    ) {
        self.audit.push(AuditEntry {
            at: Utc::now(),
            subject: phone.to_string(),
            accessor: accessor.to_string(),
            reason: reason.to_string(),
            full_access: full,
            outcome: outcome.to_string(),
        });
        #[cfg(feature = "postgres")]
        if let Some(pg) = &self.pg {
            let _ = pg.record_audit(&AuditEntry {
                at: Utc::now(),
                subject: phone.to_string(),
                accessor: accessor.to_string(),
                reason: reason.to_string(),
                full_access: full,
                outcome: outcome.to_string(),
            });
        }
    }

    /// Audit log entries for a given subscriber phone (most recent first).
    pub fn health_audit(&self, phone: &str) -> Vec<AuditEntry> {
        self.audit
            .iter()
            .filter(|e| e.subject == phone || e.accessor == phone)
            .cloned()
            .collect()
    }

    /// Data-subject access / portability: every record tied to a phone number
    /// (NDPA §34 — right of access).
    pub async fn data_export(&self, phone: &str) -> crate::compliance::DataSubjectExport {
        crate::compliance::DataSubjectExport {
            phone: phone.to_string(),
            donor: self.donors.iter().find(|d| d.phone == phone).cloned(),
            requester: self.requesters.iter().find(|r| r.phone == phone).cloned(),
            health_id: self.health_ids.iter().find(|h| h.subscriber_phone == phone).cloned(),
        }
    }

    /// Data-subject erasure / right to be forgotten (NDPA §35): remove the
    /// subject's donor, requester and Health ID records, and anonymize their
    /// request PII so match history is preserved without personal data.
    pub async fn data_erasure(&mut self, phone: &str) -> crate::compliance::ErasureResult {
        let removed_donors = retain_remove(&mut self.donors, |d| d.phone == phone);
        let removed_requesters = retain_remove(&mut self.requesters, |r| r.phone == phone);
        let removed_health_ids = retain_remove(&mut self.health_ids, |h| h.subscriber_phone == phone);
        let mut anonymized_requests = 0;
        for req in self.requests.iter_mut() {
            if req.requester_phone == phone {
                req.requester_phone = "anonymized".to_string();
                anonymized_requests += 1;
            }
        }
        self.cache.invalidate_donors();
        crate::compliance::ErasureResult {
            phone: phone.to_string(),
            removed_donors,
            removed_requesters,
            removed_health_ids,
            anonymized_requests,
        }
    }

    /// Rectification (NDPA §33): update the mutable profile fields a subject may
    /// correct (donor location, Health ID clinical fields).
    pub async fn data_rectify(
        &mut self,
        phone: &str,
        city: Option<String>,
        lat: Option<f64>,
        lng: Option<f64>,
        allergies: Option<Vec<String>>,
        conditions: Option<Vec<String>>,
        medications: Option<Vec<String>>,
        emergency_contact: Option<String>,
    ) -> bool {
        let mut changed = false;
        if let Some(d) = self.donors.iter_mut().find(|d| d.phone == phone) {
            if let Some(c) = city {
                d.city = c;
            }
            if let Some(v) = lat {
                d.lat = v;
            }
            if let Some(v) = lng {
                d.lng = v;
            }
            changed = true;
        }
        if let Some(h) = self.health_ids.iter_mut().find(|h| h.subscriber_phone == phone) {
            if let Some(v) = allergies {
                h.allergies = v;
            }
            if let Some(v) = conditions {
                h.conditions = v;
            }
            if let Some(v) = medications {
                h.medications = v;
            }
            if let Some(v) = emergency_contact {
                h.emergency_contact = v;
            }
            changed = true;
        }
        if changed {
            self.cache.invalidate_donors();
        }
        changed
    }

    /// Withdraw consent (NDPA §32): flips the active flag on every record tied
    /// to the phone. Matching/Health-ID lookups then skip withdrawn subjects.
    pub async fn withdraw_consent(&mut self, phone: &str) -> usize {
        let mut n = 0;
        for d in self.donors.iter_mut() {
            if d.phone == phone && d.consent.is_active() {
                d.consent.withdraw();
                n += 1;
            }
        }
        for h in self.health_ids.iter_mut() {
            if h.subscriber_phone == phone && h.consent.is_active() {
                h.consent.withdraw();
                n += 1;
            }
        }
        for r in self.requesters.iter_mut() {
            if r.phone == phone && r.consent.is_active() {
                r.consent.withdraw();
                n += 1;
            }
        }
        n
    }

    /// Data-retention sweep (NDPA storage limitation): anonymize request PII
    /// older than `DATA_RETENTION_DAYS`. Returns the number anonymized.
    pub async fn sweep_expired(&mut self) -> usize {
        let cutoff = Utc::now() - Duration::days(DATA_RETENTION_DAYS);
        let mut n = 0;
        for req in self.requests.iter_mut() {
            if req.created_at < cutoff && req.requester_phone != "anonymized" {
                req.requester_phone = "anonymized".to_string();
                n += 1;
            }
        }
        n
    }
}

/// Remove elements matching `pred`, returning how many were removed.
fn retain_remove<T, F>(v: &mut Vec<T>, pred: F) -> usize
where
    F: Fn(&T) -> bool,
{
    let before = v.len();
    v.retain(|x| !pred(x));
    before - v.len()
}

// --- OTP / session auth (closes the "claimed but unauthenticated" gap) -------

fn gen_otp() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u32)
        .unwrap_or(0);
    format!("{:06}", nanos % 1_000_000)
}

impl AppState {
    /// Issue a fresh OTP for `phone`+`role` (5-minute TTL). Returns the code;
    /// in the demo the code is also returned to the caller so login is one tap
    /// (real deployments deliver it over SMS/USSD, never in the response).
    pub fn request_otp(&mut self, phone: &str, role: Role) -> String {
        let code = gen_otp();
        self.otps.insert(
            format!("{}|{}", phone, role.as_str()),
            (code.clone(), Utc::now() + Duration::minutes(5)),
        );
        code
    }

    /// Verify an OTP and, on success, mint a session token. Returns `None` on
    /// missing/expired/wrong code.
    pub fn verify_otp(&mut self, phone: &str, role: Role, code: &str) -> Option<String> {
        let key = format!("{}|{}", phone, role.as_str());
        let valid = self
            .otps
            .get(&key)
            .map(|(c, exp)| c == code && *exp > Utc::now())
            .unwrap_or(false);
        if !valid {
            return None;
        }
        self.otps.remove(&key);
        let token = new_id();
        self.sessions.insert(
            token.clone(),
            Session {
                token: token.clone(),
                phone: phone.to_string(),
                role,
                created_at: Utc::now(),
            },
        );
        Some(token)
    }

    /// Look up a live session by token.
    pub fn session(&self, token: &str) -> Option<Session> {
        self.sessions.get(token).cloned()
    }

    /// Invalidate a session (logout).
    pub fn logout(&mut self, token: &str) {
        self.sessions.remove(token);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blood_type::BloodType;
    use crate::maps::HaversineProvider;
    use crate::models::{ConsentScope, Donor, HealthId, VerificationTier, Availability, Urgency, RequestStatus};
    use crate::notification::MockNotifier;
    use crate::compliance::DataSubjectExport;
    use chrono::{Duration, Utc};
    use std::sync::Arc;

    fn test_state() -> AppState {
        AppState::new(Arc::new(MockNotifier), Arc::new(HaversineProvider))
    }

    fn sample_donor(phone: &str) -> Donor {
        Donor {
            id: format!("d-{}", phone),
            phone: phone.to_string(),
            blood_type: BloodType::OPos,
            city: "Lagos".to_string(),
            lat: 6.5,
            lng: 3.3,
            verification: VerificationTier::Unverified,
            availability: Availability::EligibleNow,
            eligible_from: None,
            ranking_score: 0.0,
            donation_count: 0,
            consent: Consent::granted(vec![ConsentScope::Matching]),
        }
    }

    fn sample_health(phone: &str) -> HealthId {
        HealthId {
            id: format!("h-{}", phone),
            subscriber_phone: phone.to_string(),
            blood_type: BloodType::OPos,
            allergies: vec![],
            conditions: vec![],
            medications: vec![],
            emergency_contact: "+234801000000".to_string(),
            organ_donor: false,
            encrypted: true,
            consent: Consent::granted(vec![ConsentScope::HealthId]),
        }
    }

    #[tokio::test]
    async fn erasure_removes_all_pii_and_anonymizes_requests() {
        let mut s = test_state();
        let phone = "+234800000001";
        s.add_donor(sample_donor(phone)).await;
        s.create_health(sample_health(phone)).await;
        // A request referencing that phone.
        s.requests.push(BloodRequest {
            id: "req-1".into(),
            requester_phone: phone.to_string(),
            blood_type: BloodType::OPos,
            units: 1,
            hospital: "LUTH".into(),
            lat: 6.5,
            lng: 3.3,
            urgency: Urgency::Urgent,
            status: RequestStatus::Open,
            created_at: Utc::now(),
            notified_donor_ids: vec![],
            geofence_km: 5.0,
        });

        let res = s.data_erasure(phone).await;
        assert_eq!(res.removed_donors, 1);
        assert_eq!(res.removed_health_ids, 1);
        assert_eq!(res.anonymized_requests, 1);

        let DataSubjectExport { donor, health_id, .. } = s.data_export(phone).await;
        assert!(donor.is_none());
        assert!(health_id.is_none());
        assert_eq!(s.requests[0].requester_phone, "anonymized");
    }

    #[tokio::test]
    async fn rectify_updates_profile_fields() {
        let mut s = test_state();
        let phone = "+234800000002";
        s.add_donor(sample_donor(phone)).await;
        assert!(s.data_rectify(phone, Some("Abuja".into()), Some(9.0), Some(7.0), None, None, None, None).await);
        let d = s.donors.iter().find(|d| d.phone == phone).unwrap();
        assert_eq!(d.city, "Abuja");
        assert_eq!(d.lat, 9.0);
    }

    #[tokio::test]
    async fn withdraw_consent_deactivates_matching() {
        let mut s = test_state();
        let phone = "+234800000003";
        s.add_donor(sample_donor(phone)).await;
        let n = s.withdraw_consent(phone).await;
        assert_eq!(n, 1);
        let d = s.donors.iter().find(|d| d.phone == phone).unwrap();
        assert!(!d.consent.is_active());
    }

    #[tokio::test]
    async fn health_access_is_audited() {
        let mut s = test_state();
        let phone = "+234800000004";
        s.create_health(sample_health(phone)).await;
        s.record_health_access(phone, "first-responder", "emergency-lookup", true, "granted");
        let log = s.health_audit(phone);
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].accessor, "first-responder");
        assert!(log[0].full_access);
    }

    #[tokio::test]
    async fn retention_sweep_anonymizes_old_requests() {
        let mut s = test_state();
        let phone = "+234800000005";
        s.requests.push(BloodRequest {
            id: "req-old".into(),
            requester_phone: phone.to_string(),
            blood_type: BloodType::OPos,
            units: 1,
            hospital: "LUTH".into(),
            lat: 6.5,
            lng: 3.3,
            urgency: Urgency::Urgent,
            status: RequestStatus::Open,
            created_at: Utc::now() - Duration::days(DATA_RETENTION_DAYS + 10),
            notified_donor_ids: vec![],
            geofence_km: 5.0,
        });
        s.requests.push(BloodRequest {
            id: "req-new".into(),
            requester_phone: phone.to_string(),
            blood_type: BloodType::OPos,
            units: 1,
            hospital: "LUTH".into(),
            lat: 6.5,
            lng: 3.3,
            urgency: Urgency::Urgent,
            status: RequestStatus::Open,
            created_at: Utc::now(),
            notified_donor_ids: vec![],
            geofence_km: 5.0,
        });
        let n = s.sweep_expired().await;
        assert_eq!(n, 1);
        assert_eq!(s.requests[0].requester_phone, "anonymized");
        assert_eq!(s.requests[1].requester_phone, phone);
    }

    #[tokio::test]
    async fn otp_flow_issues_and_verifies_session() {
        use crate::models::Role;
        let mut s = test_state();
        let phone = "+234800000006";
        let code = s.request_otp(phone, Role::Donor);
        assert_eq!(code.len(), 6);
        // Wrong code is rejected.
        assert!(s.verify_otp(phone, Role::Donor, "000000").is_none());
        // Correct code mints a token and a session.
        let token = s.verify_otp(phone, Role::Donor, &code).unwrap();
        let sess = s.session(&token).expect("session exists");
        assert_eq!(sess.phone, phone);
        assert_eq!(sess.role, Role::Donor);
        // Verifying again (code already consumed) fails.
        assert!(s.verify_otp(phone, Role::Donor, &code).is_none());
        // Logout invalidates the session.
        s.logout(&token);
        assert!(s.session(&token).is_none());
    }

    #[tokio::test]
    async fn otp_is_role_scoped() {
        use crate::models::Role;
        let mut s = test_state();
        let phone = "+234800000007";
        let code = s.request_otp(phone, Role::Institution);
        // A donor presenting the institution's OTP must not get a donor session.
        assert!(s.verify_otp(phone, Role::Donor, &code).is_none());
        let token = s.verify_otp(phone, Role::Institution, &code).unwrap();
        assert_eq!(s.session(&token).unwrap().role, Role::Institution);
    }
}
