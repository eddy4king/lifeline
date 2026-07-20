pub fn badge(tier: &str) -> String {
    let verified = tier == "LabVerified" || tier == "Endorsed";
    let cls = if verified { "badge verified" } else { "badge self" };
    format!("<span class=\"{}\">{}</span>", cls, tier)
}

pub fn fmt(n: f64) -> String {
    format!("{:.2}", n)
}

pub fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}
