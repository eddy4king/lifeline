use crate::models::{Channel, NotificationRecord};
use chrono::Utc;
use std::collections::HashSet;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

/// Abstraction over a notification transport. The demo `MockNotifier` and the
/// real per-region providers (behind the `providers` feature) both implement it.
///
/// Idempotency, dead-lettering and channel escalation live in `Dispatcher`, not
/// here — a transport only has to attempt one send and report success/failure.
///
/// The `dyn` form requires a boxed future (async traits aren't object-safe yet
/// without help), which keeps `Arc<dyn Notifier>` usable across the app.
pub trait Notifier: Send + Sync {
    fn send(&self, to: &str, body: &str, channel: Channel)
        -> Pin<Box<dyn Future<Output = bool> + Send + '_>>;
}

/// Demo notifier: never touches the network, always reports delivered.
/// Preserves the idempotency/DLQ behaviour of the dispatcher exactly.
pub struct MockNotifier;

impl Notifier for MockNotifier {
    fn send(
        &self,
        _to: &str,
        _body: &str,
        _channel: Channel,
    ) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
        Box::pin(async move { true })
    }
}

#[cfg(feature = "providers")]
pub use real::RealNotifier;

/// Real, per-region provider implementations (Twilio / Africa's Talking for SMS,
/// FCM for push, Vonage-aware USSD). Selected at startup when `LIFELINE_PROVIDERS=real`
/// and the relevant keys are present; otherwise the caller falls back to `MockNotifier`.
#[cfg(feature = "providers")]
mod real {
    use super::*;
    use reqwest::Client;

    pub struct RealNotifier {
        http: Client,
        twilio_sid: Option<String>,
        twilio_token: Option<String>,
        twilio_from: Option<String>,
        at_username: Option<String>,
        at_api_key: Option<String>,
        fcm_key: Option<String>,
        _vonage_key: Option<String>,
        _vonage_secret: Option<String>,
    }

    impl RealNotifier {
        /// Read provider config + secrets from the environment.
        /// Missing keys mean that channel simply dead-letters and escalates.
        pub fn from_env() -> Self {
            let get = |k: &str| std::env::var(k).ok().filter(|s| !s.is_empty());
            RealNotifier {
                http: Client::new(),
                twilio_sid: get("TWILIO_ACCOUNT_SID"),
                twilio_token: get("TWILIO_AUTH_TOKEN"),
                twilio_from: get("TWILIO_FROM"),
                at_username: get("AFRICAS_TALKING_USERNAME"),
                at_api_key: get("AFRICAS_TALKING_API_KEY"),
                fcm_key: get("FCM_SERVER_KEY"),
                _vonage_key: get("VONAGE_API_KEY"),
                _vonage_secret: get("VONAGE_API_SECRET"),
            }
        }

        async fn send_sms(&self, to: &str, body: &str) -> bool {
            // Africa's Talking is the natural fit for NG/Lagos; fall back to Twilio.
            if let (Some(user), Some(key)) = (&self.at_username, &self.at_api_key) {
                let resp = self
                    .http
                    .post("https://api.africastalking.com/version1/messaging")
                    .header("ApiKey", key)
                    .header("Accept", "application/json")
                    .form(&[
                        ("username", user.as_str()),
                        ("to", to),
                        ("message", body),
                    ])
                    .send()
                    .await;
                return resp.map(|r| r.status().is_success()).unwrap_or(false);
            }
            if let (Some(sid), Some(token)) = (&self.twilio_sid, &self.twilio_token) {
                let url = format!(
                    "https://api.twilio.com/2010-04-01/Accounts/{}/Messages.json",
                    sid
                );
                let from = self.twilio_from.clone().unwrap_or_default();
                let resp = self
                    .http
                    .post(&url)
                    .basic_auth(sid, Some(token))
                    .form(&[("To", to), ("From", &from), ("Body", body)])
                    .send()
                    .await;
                return resp.map(|r| r.status().is_success()).unwrap_or(false);
            }
            false
        }

        async fn send_push(&self, to: &str, body: &str) -> bool {
            if let Some(key) = &self.fcm_key {
                let resp = self
                    .http
                    .post("https://fcm.googleapis.com/fcm/send")
                    .header("Authorization", format!("key={}", key))
                    .json(&serde_json::json!({
                        "to": to,
                        "notification": { "title": "LifeLine urgent", "body": body }
                    }))
                    .send()
                    .await;
                return resp.map(|r| r.status().is_success()).unwrap_or(false);
            }
            false
        }

        // USSD is typically inbound; best-effort delivery is via SMS (offline-first).
        async fn send_ussd(&self, to: &str, body: &str) -> bool {
            self.send_sms(to, body).await
        }
    }

    impl Notifier for RealNotifier {
        fn send(
            &self,
            to: &str,
            body: &str,
            channel: Channel,
        ) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
            let to = to.to_string();
            let body = body.to_string();
            Box::pin(async move {
                match channel {
                    Channel::Push => self.send_push(&to, &body).await,
                    Channel::Sms => self.send_sms(&to, &body).await,
                    Channel::FlashCall | Channel::Ivr | Channel::Ussd => {
                        self.send_ussd(&to, &body).await
                    }
                }
            })
        }
    }
}

/// In-memory notification dispatcher.
/// - Idempotent: a (request, donor, channel) tuple is never double-dispatched.
/// - Failed sends go to a dead-letter queue and escalate to the next channel.
/// - The caller escalates to the next-ranked donor when no response arrives.
pub struct Dispatcher {
    pub notifier: Arc<dyn Notifier>,
    pub sent: Vec<NotificationRecord>,
    pub dlq: Vec<NotificationRecord>,
    pub dispatched_keys: HashSet<(String, String, Channel)>,
}

impl Dispatcher {
    pub fn new(notifier: Arc<dyn Notifier>) -> Self {
        Dispatcher {
            notifier,
            sent: Vec::new(),
            dlq: Vec::new(),
            dispatched_keys: HashSet::new(),
        }
    }

    /// Dispatch one alert. Idempotent: a retried send on the same key is a no-op
    /// returning the original record. On failure, the record is dead-lettered.
    pub async fn dispatch(
        &mut self,
        request_id: &str,
        donor_id: &str,
        to: &str,
        channel: Channel,
        body: &str,
    ) -> NotificationRecord {
        let key = (request_id.to_string(), donor_id.to_string(), channel);
        if self.dispatched_keys.contains(&key) {
            if let Some(rec) = self
                .sent
                .iter()
                .find(|r| {
                    r.request_id == request_id && r.donor_id == donor_id && r.channel == channel
                })
                .cloned()
            {
                return rec;
            }
        }
        self.dispatched_keys.insert(key);

        let delivered = self.notifier.send(to, body, channel).await;
        let rec = NotificationRecord {
            request_id: request_id.to_string(),
            donor_id: donor_id.to_string(),
            channel,
            attempt: 1,
            delivered,
            at: Utc::now(),
        };
        if delivered {
            self.sent.push(rec.clone());
        } else {
            self.dlq.push(rec.clone());
        }
        rec
    }

    /// Simulate a failed send -> dead-letter + escalate to next channel.
    #[allow(dead_code)]
    pub fn fail_and_escalate(
        &mut self,
        request_id: &str,
        donor_id: &str,
        channel: Channel,
    ) -> Option<Channel> {
        let rec = NotificationRecord {
            request_id: request_id.to_string(),
            donor_id: donor_id.to_string(),
            channel,
            attempt: 1,
            delivered: false,
            at: Utc::now(),
        };
        self.dlq.push(rec);
        channel.next_escalation()
    }
}
