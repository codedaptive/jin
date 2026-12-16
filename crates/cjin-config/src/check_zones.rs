//! The zones and the paths they hold.
use cjin_cases::JinConfig;
use std::path::{Component, Path};

/// Err when a zone path, as written, is absolute or climbs out with `..`: what `normal_path` cannot make plain.
pub(super) fn check_written(config: &JinConfig) -> Result<(), String> {
    for zone in &config.zones {
        for path in &zone.paths {
            let climbs = Path::new(path).components().any(|c| matches!(c, Component::ParentDir | Component::RootDir | Component::Prefix(_)));
            if climbs || path.starts_with('/') || path.starts_with('\\') {
                return Err(format!("zone {} holds {path:?}; a zone path is relative to the repository, with no . or ..", zone.name));
            }
        }
    }
    Ok(())
}

/// Err when a zone has no name or no path, when two zones share a name, when a path is empty once written as
/// `normal_path` writes it (`.` is the top, which holds every zone), or when a path is held by two zones (the same
/// path, or one inside the other). Paths are compared as `normal_path` writes them.
pub(super) fn check_zones(config: &JinConfig) -> Result<(), String> {
    let mut held: Vec<(&str, &str)> = Vec::new();
    for (i, zone) in config.zones.iter().enumerate() {
        if zone.name.is_empty() || zone.name.contains(char::is_whitespace) {
            return Err(format!("zone {:?} needs a name of one word.", zone.name));
        }
        if config.zones[..i].iter().any(|z| z.name == zone.name) {
            return Err(format!("zone {} is declared twice.", zone.name));
        }
        if zone.paths.is_empty() {
            return Err(format!("zone {} holds no path. Give it paths = [\"<folder>\", ...].", zone.name));
        }
        for path in &zone.paths {
            let plain = !path.is_empty() && Path::new(path).components().all(|c| matches!(c, Component::Normal(_)));
            if !plain {
                return Err(format!("zone {} holds {path:?}; a zone path is relative to the repository, with no . or ..", zone.name));
            }
            if let Some((other, _)) = held.iter().find(|(_, p)| inside(p, path) || inside(path, p)) {
                return Err(format!("{path} is held by zone {} and zone {other}; a path belongs to one zone.", zone.name));
            }
            held.push((&zone.name, path));
        }
    }
    Ok(())
}

/// Whether `path` is `folder` or lies inside it, by whole path parts.
fn inside(path: &str, folder: &str) -> bool {
    path == folder || path.strip_prefix(folder).is_some_and(|rest| rest.starts_with('/'))
}
