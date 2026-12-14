mod config;
mod discord;
mod http;
mod release;
mod sources;
mod state;
use std::{collections::HashSet, path::PathBuf};
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
fn run() -> Result<()> {
    let mut config = PathBuf::from("plugins.json");
    let mut path = PathBuf::from("state/releases.json");
    let mut dry = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--config" => config = args.next().ok_or("Missing config path")?.into(),
            "--state" => path = args.next().ok_or("Missing state path")?.into(),
            "--dry-run" => dry = true,
            "--help" => {
                println!("upstream-updates [--config PATH] [--state PATH] [--dry-run]");
                return Ok(());
            }
            _ => return Err("Unknown argument".into()),
        }
    }
    let c = config::load(&config)?;
    let _lock = if dry { None } else { Some(state::lock(&path)?) };
    let mut s = state::load(&path)?;
    let d = if dry {
        None
    } else {
        Some(discord::Discord::load()?)
    };
    let a = http::agent();
    let mut failed = false;
    let mut blocked = HashSet::new();
    let mut delivery_failed = false;
    for p in &c.plugins {
        if blocked.contains(&p.source) {
            continue;
        }
        let r = match sources::fetch(&a, p) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{}: upstream request or response failed", p.name);
                if matches!(
                    e.downcast_ref::<ureq::Error>(),
                    Some(ureq::Error::StatusCode(429 | 403))
                ) {
                    blocked.insert(p.source);
                }
                failed = true;
                continue;
            }
        };
        let k = p.key();
        if dry {
            println!("{}: {:?}", p.name, r);
            continue;
        }
        match s.get(&k) {
            None => {
                println!("{}: baseline", p.name);
                s.insert(k, r);
                state::save(&path, &s)?;
            }
            Some(old) => {
                if let Some(r) = r {
                    if old.as_ref().is_none_or(|o| r.is_newer_than(o)) && !delivery_failed {
                        if d.as_ref().unwrap().send(&a, p, old.as_ref(), &r).is_err() {
                            eprintln!("{}: notification failed; will retry", p.name);
                            delivery_failed = true;
                            failed = true;
                        } else {
                            println!("{}: update {}", p.name, r.version);
                            s.insert(k, Some(r));
                            state::save(&path, &s)?;
                        }
                    }
                }
            }
        }
    }
    if failed {
        Err("One or more checks failed".into())
    } else {
        Ok(())
    }
}
