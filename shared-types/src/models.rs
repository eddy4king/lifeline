use crate::blood_type::BloodType;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VerificationTier {
    Unverified,    // self-reported
    PhoneVerified, // OTP
    LabVerified,   // blood type confirmed by lab/blood bank
    Endorsed,      // institution vouches for reliability
}

impl VerificationTier {
    pub fn label(&self) -> &'static str {
        match self {
            VerificationTier::Unverified => "Self-reported",
            VerificationTier::PhoneVerified => "Phone-verified",
            VerificationTier::LabVerified => "Lab-verified",
            VerificationTier::Endorsed => "Institutionally endorsed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Availability {
    EligibleNow,
    IneligibleUntil, // donated recently
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Donor {
    pub id: String,
    pub phone: String,
    pub blood_type: BloodType,
    pub city: String,
    pub lat: f64,
    pub lng: f64,
    pub verification: VerificationTier,
    pub availability: Availability,
    pub eligible_from: Option<DateTime<Utc>>,
    pub ranking_score: f64,
    pub donation_count: u32,
    /// NDPA 2023 lawful-basis record (PRD §15 compliance pass).
    pub consent: Consent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Requester {
    pub id: String,
    pub phone: String,
    pub requests: Vec<String>,
    /// NDPA 2023 lawful-basis record (PRD §15 compliance pass).
    pub consent: Consent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Institution {
    pub id: String,
    pub name: String,
    pub license_number: String,
    pub lat: f64,
    pub lng: f64,
    pub verified: bool,
    pub ranking_score: f64,
    /// NDPA 2023 lawful-basis record (PRD §15 compliance pass).
    pub consent: Consent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Urgency {
    Critical,
    Urgent,
    Standard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RequestStatus {
    Open,
    Matched,
    Fulfilled,
    Expired,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BloodRequest {
    pub id: String,
    pub requester_phone: String,
    pub blood_type: BloodType,
    pub units: u32,
    pub hospital: String,
    pub lat: f64,
    pub lng: f64,
    pub urgency: Urgency,
    pub status: RequestStatus,
    pub created_at: DateTime<Utc>,
    pub notified_donor_ids: Vec<(String, bool)>, // (donor_id, accepted?)
    pub geofence_km: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthId {
    pub id: String,
    #[allow(dead_code)]
    pub subscriber_phone: String,
    pub blood_type: BloodType,
    pub allergies: Vec<String>,
    pub conditions: Vec<String>,
    pub medications: Vec<String>,
    pub emergency_contact: String,
    pub organ_donor: bool,
    pub encrypted: bool,
    /// NDPA 2023 lawful-basis record (PRD §15 compliance pass).
    pub consent: Consent,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Channel {
    Push,
    Sms,
    Ussd,
    FlashCall,
    Ivr,
}

impl Channel {
    pub fn next_escalation(&self) -> Option<Channel> {
        match self {
            Channel::Push => Some(Channel::Sms),
            Channel::Sms => Some(Channel::Ussd),
            Channel::Ussd => Some(Channel::FlashCall),
            Channel::FlashCall => Some(Channel::Ivr),
            Channel::Ivr => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationRecord {
    pub request_id: String,
    pub donor_id: String,
    pub channel: Channel,
    pub attempt: u32,
    pub delivered: bool,
    pub at: DateTime<Utc>,
}

impl std::fmt::Display for VerificationTier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            VerificationTier::Unverified => "Unverified",
            VerificationTier::PhoneVerified => "PhoneVerified",
            VerificationTier::LabVerified => "LabVerified",
            VerificationTier::Endorsed => "Endorsed",
        };
        write!(f, "{}", s)
    }
}

impl std::fmt::Display for Availability {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Availability::EligibleNow => "EligibleNow",
                Availability::IneligibleUntil => "IneligibleUntil",
            }
        )
    }
}

impl std::fmt::Display for Urgency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Urgency::Critical => "Critical",
                Urgency::Urgent => "Urgent",
                Urgency::Standard => "Standard",
            }
        )
    }
}

impl std::fmt::Display for RequestStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                RequestStatus::Open => "Open",
                RequestStatus::Matched => "Matched",
                RequestStatus::Fulfilled => "Fulfilled",
                RequestStatus::Expired => "Expired",
            }
        )
    }
}

/// NDPA 2023 / NDPC consent scope. Health data is special-category personal
/// data, so explicit, scoped, withdrawable consent is the primary lawful basis
/// (PRD §15 compliance pass).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConsentScope {
    /// Be matched to urgent blood requests.
    Matching,
    /// Store + share the Emergency Health ID with first responders.
    HealthId,
    /// Anonymized analytics/research (off by default).
    Research,
}

impl ConsentScope {
    pub fn as_str(&self) -> &'static str {
        match self {
            ConsentScope::Matching => "matching",
            ConsentScope::HealthId => "health-id",
            ConsentScope::Research => "research",
        }
    }
}

/// A lawful-basis / consent record. Captures the privacy-notice version the
/// data subject accepted, the scopes granted, and any later withdrawal.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Consent {
    /// Privacy-notice version the subject accepted (bump on any notice change).
    pub version: String,
    pub granted_at: DateTime<Utc>,
    pub scopes: Vec<ConsentScope>,
    /// Set when the subject withdraws; `None` means still active.
    pub withdrawn_at: Option<DateTime<Utc>>,
}

impl Consent {
    /// Build an active consent record for the given scopes under the current
    /// privacy notice.
    pub fn granted(scopes: Vec<ConsentScope>) -> Self {
        Consent {
            version: PRIVACY_NOTICE_VERSION.to_string(),
            granted_at: Utc::now(),
            scopes,
            withdrawn_at: None,
        }
    }

    /// Whether this consent is currently active (not withdrawn).
    pub fn is_active(&self) -> bool {
        self.withdrawn_at.is_none()
    }

    /// Whether a specific scope is currently granted.
    pub fn covers(&self, scope: ConsentScope) -> bool {
        self.is_active() && self.scopes.contains(&scope)
    }

    /// Withdraw all scopes (right to withdraw consent at any time, NDPA §32).
    pub fn withdraw(&mut self) {
        self.withdrawn_at = Some(Utc::now());
    }
}

/// One entry in the Emergency Health ID access log. The health-ID store is
/// kept logically separate and must be fully access-logged (PRD constraints):
/// regulators ask for this log first.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    pub at: DateTime<Utc>,
    /// Subject whose record was accessed (subscriber phone).
    pub subject: String,
    /// Who looked: a phone number, "system", or "first-responder".
    pub accessor: String,
    /// Why the lookup happened (e.g. "emergency-lookup").
    pub reason: String,
    /// Whether the full (vs limited) profile was returned.
    pub full_access: bool,
    /// "granted" or "denied".
    pub outcome: String,
}

/// Current privacy-notice version. Bump (and update `privacy_notice()`) on any
/// change to processing, so recorded consent versions stay meaningful.
pub const PRIVACY_NOTICE_VERSION: &str = "2026-07-19";

/// Maximum retention (days) for request PII before it is anonymized. NDPA
/// requires data minimisation and storage limitation (PRD §15).
pub const DATA_RETENTION_DAYS: i64 = 365;

/// Account role. The three first-class LifeLine personas map 1:1 to auth roles.
/// One phone number may hold several roles, but they are not merged by default
/// (PRD constraints). Used by the OTP/session auth layer (the demo previously
/// let accounts be *claimed* but not *authenticated*).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Donor,
    Requester,
    Institution,
}

impl Role {
    pub fn as_str(&self) -> &'static str {
        match self {
            Role::Donor => "donor",
            Role::Requester => "requester",
            Role::Institution => "institution",
        }
    }
    pub fn from_str(s: &str) -> Role {
        match s {
            "requester" => Role::Requester,
            "institution" => Role::Institution,
            _ => Role::Donor,
        }
    }
}

/// An authenticated session, issued after OTP verification. Token is an opaque
/// bearer credential; the session records the verified phone + role.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub token: String,
    #[allow(dead_code)]
    pub phone: String,
    pub role: Role,
    pub created_at: DateTime<Utc>,
}

pub fn new_id() -> String {
    Uuid::new_v4().to_string()
}
