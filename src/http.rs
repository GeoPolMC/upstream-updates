use crate::Result;
use serde::de::DeserializeOwned;
use std::time::Duration;
pub fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .max_redirects(0)
        .build()
        .into()
}
pub fn get<T: DeserializeOwned>(a: &ureq::Agent, url: &str, token: Option<&str>) -> Result<T> {
    let mut r = a
        .get(url)
        .header("User-Agent", "GeoPolMC/upstream-updates")
        .header("Accept", "application/json");
    if let Some(t) = token.filter(|t| !t.trim().is_empty()) {
        r = r.header("Authorization", format!("Bearer {t}"));
    }
    let mut res = r.call()?;
    Ok(serde_json::from_reader(
        res.body_mut().with_config().limit(8_000_000).reader(),
    )?)
}
pub fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char)
        } else {
            out.push_str(&format!("%{b:02X}"))
        }
    }
    out
}
