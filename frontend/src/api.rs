use gloo_net::http::Request;
use serde_json::Value;

use crate::session::get_token;

pub async fn api_post_json(path: &str, body: &str) -> Option<Value> {
    let token = get_token();
    let mut builder = Request::post(&format!("/api{}", path)).header("Content-Type", "application/json");
    if !token.is_empty() {
        builder = builder.header("Authorization", &format!("Bearer {}", token));
    }
    let r = builder.body(body.to_string()).ok()?.send().await.ok()?;
    r.json::<Value>().await.ok()
}

pub async fn api_get_json(path: &str) -> Option<Value> {
    let r = Request::get(&format!("/api{}", path)).send().await.ok()?;
    r.json::<Value>().await.ok()
}
