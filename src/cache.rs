use crate::models::Donor;
use redis::Commands;

const DONORS_KEY: &str = "lifeline:donors";
const TTL_SECS: u64 = 300;

/// Redis cache for hot read paths (donor availability + ranking), per PRD §13.3.
/// Degrades gracefully: if Redis is unreachable at startup, the cache is disabled
/// and the app falls back to the in-memory store (so `make dev` works without Redis).
pub struct Cache {
    client: Option<redis::Client>,
}

impl Cache {
    pub fn new() -> Self {
        let url = std::env::var("REDIS_URL")
            .unwrap_or_else(|_| "redis://127.0.0.1:6379/".to_string());
        match redis::Client::open(url) {
            Ok(client) => match client.get_connection() {
                Ok(_) => {
                    println!("[cache] Redis connected — donor cache enabled");
                    Cache { client: Some(client) }
                }
                Err(e) => {
                    eprintln!("[cache] Redis unreachable ({}): running WITHOUT cache", e);
                    Cache { client: None }
                }
            },
            Err(e) => {
                eprintln!("[cache] Redis client error ({}): running WITHOUT cache", e);
                Cache { client: None }
            }
        }
    }

    pub fn get_donors(&self) -> Option<Vec<Donor>> {
        let client = self.client.as_ref()?;
        let mut con = client.get_connection().ok()?;
        let data: Option<String> = con.get(DONORS_KEY).ok()?;
        serde_json::from_str(&data?).ok()
    }

    pub fn set_donors(&self, donors: &[Donor]) {
        if let Some(client) = &self.client {
            if let Ok(mut con) = client.get_connection() {
                if let Ok(json) = serde_json::to_string(donors) {
                    let _: Result<(), _> = con.set_ex(DONORS_KEY, json, TTL_SECS);
                }
            }
        }
    }

    pub fn invalidate_donors(&self) {
        if let Some(client) = &self.client {
            if let Ok(mut con) = client.get_connection() {
                let _: Result<(), _> = con.del(DONORS_KEY);
            }
        }
    }
}
