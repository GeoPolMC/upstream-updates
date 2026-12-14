use crate::{Result, config::Plugin, release::Release, sources};
use serde_json::{Value, json};
pub struct Discord {
    url: String,
    role: String,
}
fn clean(s: &str, n: usize) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(n)
        .collect()
}
impl Discord {
    pub fn load() -> Result<Self> {
        let url = std::env::var("DISCORD_WEBHOOK_URL")?;
        let url = url.trim_end_matches('/');
        let valid = url
            .strip_prefix("https://discord.com/api/webhooks/")
            .and_then(|s| s.split_once('/'))
            .is_some_and(|(id, t)| {
                !id.is_empty()
                    && id.bytes().all(|b| b.is_ascii_digit())
                    && !t.is_empty()
                    && t.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
            });
        if !valid {
            return Err("Invalid Discord webhook URL".into());
        }
        let role = std::env::var("DISCORD_ROLE_ID").unwrap_or_default();
        if !role.is_empty()
            && (!(17..=20).contains(&role.len()) || !role.bytes().all(|b| b.is_ascii_digit()))
        {
            return Err("Invalid Discord role ID".into());
        }
        Ok(Self {
            url: format!("{url}?wait=true"),
            role,
        })
    }
    pub fn send(
        &self,
        a: &ureq::Agent,
        p: &Plugin,
        old: Option<&Release>,
        r: &Release,
    ) -> Result<()> {
        let version = old.map_or_else(
            || r.version.clone(),
            |o| format!("{} → {}", o.version, r.version),
        );
        let compatibility = p.minecraft.as_ref().map_or_else(
            || "Verify Minecraft compatibility before installing".to_string(),
            |v| format!("Lists Minecraft {v} on Modrinth"),
        );
        let mut body = json!({"allowed_mentions":{"parse":[]},"embeds":[{"title":format!("{} update available",clean(&p.name,200)),"url":sources::url(p,r),"fields":[{"name":"Version","value":clean(&version,250),"inline":true},{"name":"Source","value":p.source.name(),"inline":true},{"name":"Compatibility","value":compatibility}]}]});
        if !self.role.is_empty() {
            body["content"] = json!(format!("<@&{}>", self.role));
            body["allowed_mentions"]["roles"] = json!([self.role]);
        }
        let mut res = a
            .post(&self.url)
            .send_json(&body)
            .map_err(|_| "Discord request failed")?;
        let v: Value =
            serde_json::from_reader(res.body_mut().with_config().limit(1_000_000).reader())
                .map_err(|_| "Invalid Discord response")?;
        if v["id"].as_str().is_none_or(str::is_empty) {
            return Err("Discord did not confirm delivery".into());
        }
        Ok(())
    }
}
