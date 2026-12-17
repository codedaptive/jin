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

/// The freshness flag describes the invocation, not the compilation.
pub(super) fn key(message: &Value) -> String {
    let mut stable = message.clone();
    stable.as_object_mut().unwrap().remove("fresh");
    format!("{}unit:{stable}", cjin_store::CARGO_EVIDENCE)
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
    /// Registry and git sources are pinned by Cargo.lock. Local path dependencies need their own evidence.
    pub(super) fn from_output(meta: &Value, output: &str) -> Result<Vec<Self>, String> {
        let mut units = Vec::new();
        for message in output.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()) {
            if message["reason"] != "compiler-artifact" {
                continue;
            }
            let package = meta["packages"].as_array().into_iter().flatten()
                .find(|p| p["manifest_path"] == message["manifest_path"]).ok_or("unknown Cargo manifest")?;
            if !package["source"].is_null() {
                continue;
            }
            let name = package["name"].as_str().ok_or("missing package name")?;
            let image = message["executable"].as_str().or_else(|| message["filenames"][0].as_str())
                .ok_or("missing Cargo artifact")?;
            let image = super::snapshot::resolved(Path::new(image));
            let hash = blob_id(&std::fs::read(&image).map_err(|e| format!("{}: {e}", image.display()))?);
            let fresh = message["fresh"] != false;
            units.push(Self { image, hash, fresh, message, package: name.into() });
        }
        Ok(units)
    }

    /// Rustc writes the .d beside the original, before Cargo publishes a bin or example.
    pub(super) fn owns(&self, path: &Path) -> bool {
        if path.extension().is_none_or(|ext| ext != "d") {
            return false;
        }
        if path == self.image.with_extension("d") {
            return true;
        }
        let Some(stem) = path.file_stem().and_then(|p| p.to_str()) else { return false };
        if let Some((_, name)) = product(&self.message) {
            let name = name.replace('-', "_");
            return stem == name || suffix(stem, &name).is_some();
        }
        let file = self.image.file_stem().and_then(|p| p.to_str()).unwrap_or("");
        self.image.parent() == path.parent() && file.strip_prefix("lib") == Some(stem)
    }
}
