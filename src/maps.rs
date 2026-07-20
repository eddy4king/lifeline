use crate::matching::MatchCandidate;
use std::future::Future;
use std::pin::Pin;

/// Distance/travel-time source for ranking candidates.
///
/// The first-pass candidate filter is always cheap haversine (or PostGIS
/// `ST_DWithin`); this provider is consulted only for the *shortlisted* few
/// (PRD §13.4 cost control) to swap straight-line distance for real travel
/// distance when a paid Maps API is configured.
pub trait DistanceProvider: Send + Sync {
    /// Real travel distances (km) from `from` to each `to` point.
    /// Returns `None` per point when unknown/unavailable (caller keeps haversine).
    /// The returned future is `'static` — both implementations clone their inputs.
    fn distances(
        &self,
        from: (f64, f64),
        to: &[(f64, f64)],
    ) -> Pin<Box<dyn Future<Output = Vec<Option<f64>>> + Send + 'static>>;
}

/// Overwrite `distance_km` on each candidate with the provider's value when
/// available, leaving haversine untouched otherwise. Free function (not a trait
/// method) so it works through `dyn DistanceProvider` without async-in-trait
/// object-safety concerns.
pub async fn enrich(
    dist: &(dyn DistanceProvider + '_),
    from: (f64, f64),
    candidates: &mut [MatchCandidate],
) {
    if candidates.is_empty() {
        return;
    }
    let to: Vec<(f64, f64)> = candidates
        .iter()
        .map(|c| (c.donor.lat, c.donor.lng))
        .collect();
    let dists = dist.distances(from, &to).await;
    for (c, d) in candidates.iter_mut().zip(dists.into_iter()) {
        if let Some(d) = d {
            c.distance_km = d;
        }
    }
}

/// Default provider: great-circle distance. Always available, zero cost.
pub struct HaversineProvider;

impl DistanceProvider for HaversineProvider {
    fn distances(
        &self,
        from: (f64, f64),
        to: &[(f64, f64)],
    ) -> Pin<Box<dyn Future<Output = Vec<Option<f64>>> + Send + 'static>> {
        let (lat1, lng1) = from;
        // Clone the slice so the returned future owns its data (no borrowed `to`).
        let to = to.to_vec();
        Box::pin(async move {
            to.into_iter()
                .map(|(lat2, lng2)| Some(crate::matching::haversine(lat1, lng1, lat2, lng2)))
                .collect()
        })
    }
}

#[cfg(feature = "providers")]
pub use real::GoogleMapsProvider;

/// Google Distance Matrix for the shortlist — one API call for all destinations,
/// so cost scales with matched donors, not with every donor in the city.
#[cfg(feature = "providers")]
mod real {
    use super::*;
    use reqwest::Client;

    pub struct GoogleMapsProvider {
        http: Client,
        key: String,
    }

    impl GoogleMapsProvider {
        pub fn from_env() -> Self {
            GoogleMapsProvider {
                http: Client::new(),
                key: std::env::var("GOOGLE_MAPS_API_KEY").unwrap_or_default(),
            }
        }
    }

    impl DistanceProvider for GoogleMapsProvider {
        fn distances(
            &self,
            from: (f64, f64),
            to: &[(f64, f64)],
        ) -> Pin<Box<dyn Future<Output = Vec<Option<f64>>> + Send + 'static>> {
            let origins = format!("{},{}", from.0, from.1);
            let destinations: Vec<String> =
                to.iter().map(|&(lat, lng)| format!("{},{}", lat, lng)).collect();
            let key = self.key.clone();
            let http = self.http.clone();
            let n = to.len();
            Box::pin(async move {
                let url = "https://maps.googleapis.com/maps/api/distancematrix/json";
                let resp = http
                    .get(url)
                    .query(&[("origins", origins.as_str()), ("key", key.as_str())])
                    .query(&[("destinations", destinations.join("|").as_str())])
                    .query(&[("units", "metric")])
                    .send()
                    .await;
                let ok = match resp {
                    Ok(r) => r.json::<serde_json::Value>().await.ok(),
                    Err(_) => None,
                };
                match ok {
                    Some(v) => v["rows"][0]["elements"]
                        .as_array()
                        .map(|els| {
                            els.iter()
                                .map(|e| {
                                    e["distance"]["value"]
                                        .as_f64()
                                        .map(|m| m / 1000.0) // metres -> km
                                })
                                .collect::<Vec<_>>()
                        })
                        .unwrap_or_else(|| vec![None; n]),
                    None => vec![None; n],
                }
            })
        }
    }
}
