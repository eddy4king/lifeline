//! NDPA 2023 / NDPC compliance surfaces (PRD §15 compliance pass).
//!
//! Nigeria's Data Protection Act 2023 treats health data as special-category
//! personal data. This module exposes the accountability + data-subject-rights
//! artefacts the regulator expects: a versioned privacy notice, and the
//! structures returned by the access / erasure / rectification endpoints.

use crate::models::{Donor, HealthId, Requester};
use serde::Serialize;

/// Machine-readable privacy notice, served at `GET /api/privacy`.
#[derive(Debug, Clone, Serialize)]
pub struct PrivacyNotice {
    pub version: &'static str,
    pub updated: &'static str,
    pub controller: &'static str,
    pub jurisdiction: &'static str,
    pub purposes: Vec<&'static str>,
    pub legal_basis: Vec<&'static str>,
    pub data_subject_rights: Vec<&'static str>,
    pub retention_days: i64,
    pub data_residency: &'static str,
    pub breach_notification_hours: u32,
    pub contact: &'static str,
}

/// Current privacy notice. Bump `PRIVACY_NOTICE_VERSION` in `lifeline-types`
/// whenever this changes so recorded consent versions stay meaningful.
pub fn privacy_notice() -> PrivacyNotice {
    PrivacyNotice {
        version: crate::models::PRIVACY_NOTICE_VERSION,
        updated: "2026-07-19",
        controller: "LifeLine Network (demo)",
        jurisdiction: "Nigeria — NDPA 2023 / NDPC; NBSC + LSBTS for blood operations",
        purposes: vec![
            "Real-time emergency blood matching",
            "Emergency Health ID lookup by first responders",
            "Donor verification & reputation",
        ],
        legal_basis: vec![
            "Explicit, withdrawable consent (matching & Health ID)",
            "Vital interests — life-saving emergency matching",
        ],
        data_subject_rights: vec![
            "Access & portability — GET /api/me?phone=",
            "Rectification — PUT /api/me",
            "Erasure / right to be forgotten — DELETE /api/me?phone=",
            "Consent withdrawal — POST /api/consent/withdraw",
        ],
        retention_days: crate::models::DATA_RETENTION_DAYS,
        data_residency: "Nigeria (Lagos) — geo-sharded; data-residency by country",
        breach_notification_hours: 72,
        contact: "dpo@lifeline.demo",
    }
}

/// Response for `GET /api/me` — everything we hold for one data subject.
#[derive(Debug, Clone, Serialize)]
pub struct DataSubjectExport {
    pub phone: String,
    pub donor: Option<Donor>,
    pub requester: Option<Requester>,
    pub health_id: Option<HealthId>,
}

/// Response for `DELETE /api/me` — what was removed / anonymized.
#[derive(Debug, Clone, Serialize)]
pub struct ErasureResult {
    pub phone: String,
    pub removed_donors: usize,
    pub removed_requesters: usize,
    pub removed_health_ids: usize,
    pub anonymized_requests: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Consent, ConsentScope};

    #[test]
    fn consent_active_until_withdrawn() {
        let mut c = Consent::granted(vec![ConsentScope::Matching]);
        assert!(c.is_active());
        assert!(c.covers(ConsentScope::Matching));
        assert!(!c.covers(ConsentScope::HealthId));
        c.withdraw();
        assert!(!c.is_active());
        assert!(!c.covers(ConsentScope::Matching));
        assert!(c.withdrawn_at.is_some());
    }

    #[test]
    fn privacy_notice_declares_rights_and_retention() {
        let n = privacy_notice();
        assert!(!n.data_subject_rights.is_empty());
        assert_eq!(n.retention_days, crate::models::DATA_RETENTION_DAYS);
        assert!(n.version.starts_with("20"));
    }
}
