//! Cargo names each compiled unit and its published image. Rustc names its own dep-info file.
use cjin_rows::blob_id;
use serde_json::Value;
use std::path::{Path, PathBuf};

pub(super) struct Compilation {
    pub message: Value,
    pub package: String,
    pub image: PathBuf,
    pub hash: String,
    pub fresh: bool,
}

pub(super) fn product(message: &Value) -> Option<(&str, &str)> {
    let target = &message["target"];
    let kind = target["kind"][0].as_str()?;
    (message["profile"]["test"] == false && matches!(kind, "bin" | "example"))
        .then_some((kind, target["name"].as_str()?))
}

/// Rustc appends a sixteen-digit hexadecimal hash to the crate name.
pub(super) fn suffix<'a>(stem: &'a str, name: &str) -> Option<&'a str> {
    stem.strip_prefix(name)?.strip_prefix('-')
        .filter(|hash| hash.len() == 16 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
}

impl Compilation {
    pub(super) fn pinned(package: &Value) -> bool {
        !package["source"].is_null()
    }

    pub(super) fn from_output(meta: &Value, output: &str) -> Result<Vec<Self>, String> {
        let mut units = Vec::new();
        for message in output.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()) {
            if message["reason"] != "compiler-artifact" {
                continue;
            }
            let package = meta["packages"].as_array().into_iter().flatten()
                .find(|p| p["manifest_path"] == message["manifest_path"]).ok_or("unknown Cargo manifest")?;
            if Self::pinned(package) {
                continue;
            }
            let name = package["name"].as_str().ok_or("missing package name")?;
            let image = message["executable"].as_str().or_else(|| message["filenames"][0].as_str())
                .ok_or("missing Cargo artifact")?;
            let image = crate::cargo_path(Path::new(image), plain_path::canonical)?;
            let hash = match std::fs::read(&image) {
                Ok(bytes) => blob_id(&bytes),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound && message["executable"].is_string() => continue,
                Err(e) => return Err(format!("{}: {e}", image.display())),
            };
            let fresh = message["fresh"] != false;
            units.push(Self { image, hash, fresh, message, package: name.into() });
        }
        Ok(units)
    }

    pub(super) fn owns(&self, path: &Path) -> bool {
        if path.extension().is_none_or(|ext| ext != "d") {
            return false;
        }
        if path == self.image.with_extension("d") {
            return true;
        }
        let Some(stem) = path.file_stem().and_then(|p| p.to_str()) else { return false };
        let matches_target = |name: &str| {
            let name = name.replace('-', "_");
            stem == name || suffix(stem, &name).is_some()
        };
        let target = &self.message["target"];
        if target["kind"][0] == "custom-build" {
            return path.parent() == self.image.parent() && target["name"].as_str().is_some_and(matches_target);
        }
        if let Some((_, name)) = product(&self.message) {
            return matches_target(name);
        }
        let file = self.image.file_stem().and_then(|p| p.to_str()).unwrap_or("");
        self.image.parent() == path.parent() && file.strip_prefix("lib") == Some(stem)
    }
}
