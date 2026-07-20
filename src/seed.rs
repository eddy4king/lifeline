use crate::models::{Availability, Consent, ConsentScope, Donor, Institution, VerificationTier};
use crate::blood_type::BloodType;
use chrono::{Duration, Utc};

/// Seeded, simulated Lagos donor pool. No real PII — coordinates are scattered
/// around Lagos (centre ~6.5244, 3.3792) for the demo only.
pub fn seed_donors() -> Vec<Donor> {
    let base_lat = 6.5244;
    let base_lng = 3.3792;
    let specs: Vec<(BloodType, VerificationTier, f64, f64, f64, u32)> = vec![
        (BloodType::OPos, VerificationTier::LabVerified, 0.010, 0.012, 92.0, 7),
        (BloodType::ONeg, VerificationTier::Endorsed, -0.008, 0.006, 88.0, 5),
        (BloodType::APos, VerificationTier::PhoneVerified, 0.005, -0.009, 70.0, 2),
        (BloodType::ANeg, VerificationTier::Unverified, -0.012, -0.004, 55.0, 1),
        (BloodType::BPos, VerificationTier::LabVerified, 0.014, 0.003, 81.0, 4),
        (BloodType::BNeg, VerificationTier::PhoneVerified, -0.004, 0.015, 64.0, 3),
        (BloodType::ABPos, VerificationTier::Unverified, 0.002, 0.020, 40.0, 0),
        (BloodType::OPos, VerificationTier::Unverified, 0.018, -0.011, 48.0, 1),
        (BloodType::APos, VerificationTier::LabVerified, -0.015, 0.010, 77.0, 6),
        (BloodType::ONeg, VerificationTier::PhoneVerified, 0.009, 0.018, 60.0, 2),
        (BloodType::BPos, VerificationTier::Endorsed, 0.006, -0.015, 85.0, 8),
        (BloodType::ANeg, VerificationTier::LabVerified, -0.010, -0.012, 79.0, 5),
    ];
    specs
        .into_iter()
        .enumerate()
        .map(|(i, (bt, ver, dlat, dlng, score, dc))| Donor {
            id: format!("donor-{:03}", i + 1),
            phone: format!("+23480{:06}", 100000 + i * 137),
            blood_type: bt,
            city: "Lagos".to_string(),
            lat: base_lat + dlat,
            lng: base_lng + dlng,
            verification: ver,
            availability: if i % 5 == 0 {
                Availability::IneligibleUntil
            } else {
                Availability::EligibleNow
            },
            eligible_from: if i % 5 == 0 {
                Some(Utc::now() + Duration::days(30))
            } else {
                None
            },
            ranking_score: score,
            donation_count: dc,
            consent: Consent::granted(vec![ConsentScope::Matching]),
        })
        .collect()
}

pub fn seed_institutions() -> Vec<Institution> {
    vec![
        Institution {
            id: "inst-luth".to_string(),
            name: "LUTH Blood Bank (Idi-Araba)".to_string(),
            license_number: "LB/2019/0042".to_string(),
            lat: 6.5170,
            lng: 3.3670,
            verified: false,
            ranking_score: 0.0,
            consent: Consent::granted(vec![ConsentScope::Matching]),
        },
        Institution {
            id: "inst-lsbts".to_string(),
            name: "Lagos State Blood Transfusion Service".to_string(),
            license_number: "LSBTS/2020/011".to_string(),
            lat: 6.5350,
            lng: 3.3450,
            verified: false,
            ranking_score: 0.0,
            consent: Consent::granted(vec![ConsentScope::Matching]),
        },
    ]
}
