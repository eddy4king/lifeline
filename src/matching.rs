use crate::blood_type::is_compatible;
use crate::models::{Availability, BloodRequest, ConsentScope, Donor};
use serde::Serialize;

pub const EARTH_RADIUS_KM: f64 = 6371.0;

/// Great-circle distance (km) between two coordinates.
pub fn haversine(lat1: f64, lng1: f64, lat2: f64, lng2: f64) -> f64 {
    let to_rad = std::f64::consts::PI / 180.0;
    let dlat = (lat2 - lat1) * to_rad;
    let dlng = (lng2 - lng1) * to_rad;
    let lat1_r = lat1 * to_rad;
    let lat2_r = lat2 * to_rad;
    let a = (dlat / 2.0).sin().powi(2)
        + lat1_r.cos() * lat2_r.cos() * (dlng / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().asin();
    EARTH_RADIUS_KM * c
}

/// A ranked match candidate with travel distance.
#[derive(Debug, Clone, Serialize)]
pub struct MatchCandidate {
    pub donor: Donor,
    pub distance_km: f64,
}

/// Find compatible, available donors within `request.geofence_km`.
/// If none, auto-expand the geofence to the whole city and flag it (PRD §13.2).
pub fn find_matches(request: &BloodRequest, donors: &[Donor]) -> (Vec<MatchCandidate>, bool) {
    let mut within: Vec<MatchCandidate> = donors
        .iter()
        .filter(|d| is_compatible(request.blood_type, d.blood_type))
        .filter(|d| d.availability == Availability::EligibleNow)
        // Skip donors who have withdrawn matching consent (NDPA §32).
        .filter(|d| d.consent.covers(ConsentScope::Matching))
        .map(|d| {
            let dist = haversine(request.lat, request.lng, d.lat, d.lng);
            MatchCandidate {
                donor: d.clone(),
                distance_km: dist,
            }
        })
        .filter(|m| m.distance_km <= request.geofence_km)
        .collect();

    if !within.is_empty() {
        within.sort_by(|a, b| {
            b.donor
                .ranking_score
                .partial_cmp(&a.donor.ranking_score)
                .unwrap()
                .then(a.distance_km.partial_cmp(&b.distance_km).unwrap())
        });
        return (within, false);
    }

    // Geofence auto-expand (PRD §13.2): re-broadcast to whole city.
    let mut expanded: Vec<MatchCandidate> = donors
        .iter()
        .filter(|d| is_compatible(request.blood_type, d.blood_type))
        .filter(|d| d.availability == Availability::EligibleNow)
        .filter(|d| d.consent.covers(ConsentScope::Matching))
        .map(|d| {
            let dist = haversine(request.lat, request.lng, d.lat, d.lng);
            MatchCandidate {
                donor: d.clone(),
                distance_km: dist,
            }
        })
        .collect();
    expanded.sort_by(|a, b| {
        b.donor
            .ranking_score
            .partial_cmp(&a.donor.ranking_score)
            .unwrap()
            .then(a.distance_km.partial_cmp(&b.distance_km).unwrap())
    });
    (expanded, true)
}
