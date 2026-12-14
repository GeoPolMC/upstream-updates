use crate::Result;
use serde::Deserialize;
use std::{collections::HashSet, fs::File, io::BufReader, path::Path};
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub plugins: Vec<Plugin>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plugin {
    pub name: String,
    pub source: Source,
    pub project: String,
    pub loader: Option<String>,
    pub minecraft: Option<String>,
}
#[derive(Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Modrinth,
    Github,
    Spigot,
}
impl Source {
    pub fn name(self) -> &'static str {
        match self {
            Self::Modrinth => "modrinth",
            Self::Github => "github",
            Self::Spigot => "spigot",
        }
    }
}
fn slug(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}
impl Plugin {
    pub fn key(&self) -> String {
        serde_json::json!([
            self.source.name(),
            if self.source == Source::Github {
                self.project.to_ascii_lowercase()
            } else {
                self.project.clone()
            },
            self.loader.as_deref().unwrap_or(""),
            self.minecraft.as_deref().unwrap_or("")
        ])
        .to_string()
    }
    fn valid(&self) -> bool {
        let project = match self.source {
            Source::Modrinth => slug(&self.project),
            Source::Github => self.project.split_once('/').is_some_and(|(a, b)| {
                slug(a)
                    && !b.is_empty()
                    && b != "."
                    && b != ".."
                    && b.bytes()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.'))
            }),
            Source::Spigot => {
                !self.project.starts_with('0')
                    && !self.project.is_empty()
                    && self.project.bytes().all(|b| b.is_ascii_digit())
            }
        };
        project
            && !self.name.trim().is_empty()
            && self.name.len() <= 256
            && (self.source == Source::Modrinth
                || (self.loader.is_none() && self.minecraft.is_none()))
            && [&self.loader, &self.minecraft]
                .into_iter()
                .flatten()
                .all(|s| {
                    !s.is_empty()
                        && s.len() <= 64
                        && s.bytes().all(|b| {
                            b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'+')
                        })
                })
    }
}
pub fn load(path: &Path) -> Result<Config> {
    let c: Config = serde_json::from_reader(BufReader::new(File::open(path)?))?;
    let mut keys = HashSet::new();
    if c.plugins.is_empty() {
        return Err("No plugins configured".into());
    }
    for p in &c.plugins {
        if !p.valid() || !keys.insert(p.key()) {
            return Err(format!("Invalid or duplicate plugin: {}", p.name).into());
        }
    }
    Ok(c)
}
