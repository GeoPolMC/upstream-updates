use crate::{
    Result,
    config::{Plugin, Source},
    http::{encode, get},
    release::Release,
};
use serde::Deserialize;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
#[derive(Deserialize)]
struct Mod {
    id: String,
    version_number: String,
    date_published: String,
    version_type: String,
}
#[derive(Deserialize)]
struct Git {
    id: u64,
    tag_name: String,
    published_at: String,
}
#[derive(Deserialize)]
struct Spigot {
    id: u64,
    uuid: Option<String>,
    name: String,
    #[serde(rename = "releaseDate")]
    release_date: i64,
}
fn date(s: &str) -> Result<i64> {
    Ok(OffsetDateTime::parse(s, &Rfc3339)?.unix_timestamp())
}
fn record(id: String, version: String, published: i64) -> Result<Release> {
    if id.is_empty() || version.trim().is_empty() {
        return Err("Invalid release metadata".into());
    }
    Ok(Release {
        id,
        version,
        published,
    })
}
pub fn fetch(a: &ureq::Agent, p: &Plugin) -> Result<Option<Release>> {
    match p.source {
        Source::Modrinth => {
            let mut url = format!(
                "https://api.modrinth.com/v2/project/{}/version?include_changelog=false",
                p.project
            );
            for (k, v) in [("loaders", &p.loader), ("game_versions", &p.minecraft)] {
                if let Some(v) = v {
                    url.push_str(&format!(
                        "&{k}={}",
                        encode(&serde_json::json!([v]).to_string())
                    ));
                }
            }
            let versions: Vec<Mod> = get(a, &url, None)?;
            let mut latest: Option<Release> = None;
            for v in versions.into_iter().filter(|v| v.version_type == "release") {
                let r = record(v.id, v.version_number, date(&v.date_published)?)?;
                if latest.as_ref().is_none_or(|old| r.is_newer_than(old)) {
                    latest = Some(r)
                }
            }
            Ok(latest)
        }
        Source::Github => {
            let token = std::env::var("GITHUB_TOKEN").ok();
            let v: Git = get(
                a,
                &format!("https://api.github.com/repos/{}/releases/latest", p.project),
                token.as_deref(),
            )?;
            Ok(Some(record(
                v.id.to_string(),
                v.tag_name,
                date(&v.published_at)?,
            )?))
        }
        Source::Spigot => {
            let v: Spigot = get(
                a,
                &format!(
                    "https://api.spiget.org/v2/resources/{}/versions/latest",
                    p.project
                ),
                None,
            )?;
            Ok(Some(record(
                v.uuid
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| v.id.to_string()),
                v.name,
                v.release_date,
            )?))
        }
    }
}
pub fn url(p: &Plugin, r: &Release) -> String {
    match p.source {
        Source::Modrinth => format!(
            "https://modrinth.com/plugin/{}/version/{}",
            p.project,
            encode(&r.id)
        ),
        Source::Github => format!(
            "https://github.com/{}/releases/tag/{}",
            p.project,
            encode(&r.version)
        ),
        Source::Spigot => format!("https://www.spigotmc.org/resources/{}/updates", p.project),
    }
}
