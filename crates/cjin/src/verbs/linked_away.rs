//! A new test file's path that a linked folder leads elsewhere (`cjin new-test`).
use cjin_cases::JinConfig;
use std::path::Path;

/// Err `3:` when a folder on the way to `file` is a link that leads out of the repository at `top`, or into another
/// zone than the one `file`'s path names (or out of a zone, or into one from outside every zone): the file would be
/// written where its path does not say. Nothing is created.
pub(crate) fn linked_away(top: &Path, file: &str, config: &JinConfig) -> Result<(), String> {
    let full = top.join(file);
    let mut existing = full.parent().map(Path::to_path_buf).unwrap_or_else(|| top.to_path_buf());
    let mut rest = Vec::new();
    while !existing.exists() {
        rest.push(existing.file_name().map(|n| n.to_os_string()).unwrap_or_default());
        if !existing.pop() {
            break;
        }
    }
    let real_top = top.canonicalize().map_err(|e| format!("4:{}: {e}", top.display()))?;
    let real = existing.canonicalize().map_err(|e| format!("4:{}: {e}", existing.display()))?;
    let Ok(inside) = real.strip_prefix(&real_top) else {
        return Err(format!("3:{file} would be written at {}, outside the repository: a folder on its path is a link that \
            leads out of it. Choose a path whose folders lie in the repository. Nothing was created.", real.display()));
    };
    let mut parts: Vec<String> = inside.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
    parts.extend(rest.iter().rev().map(|n| n.to_string_lossy().into_owned()));
    parts.push(file.rsplit('/').next().unwrap_or(file).to_string());
    let landed = parts.join("/");
    let zone_of = |path: &str| config.zones.iter().find(|z| z.paths.iter().any(|p| cjin_cases::path_within(p, path))).map(|z| z.name.clone());
    if zone_of(&landed) != zone_of(file) {
        let name = |zone: Option<String>| zone.map_or("no zone".to_string(), |z| format!("zone {z}"));
        return Err(format!("3:{file} would be written at {landed} ({}), not where its path says ({}): a folder on its path \
            is a link. Choose a path with no linked folder. Nothing was created.", name(zone_of(&landed)), name(zone_of(file))));
    }
    Ok(())
}
