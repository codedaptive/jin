//! Cargo names each compiled unit and its published image. Rustc names its own dep-info file.
use super::snapshot::{resolved, stamp, Stamp};
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub(super) struct Compilation {
    pub message: Value,
    pub package: String,
    pub image: PathBuf,
    pub hash: String,
    pub stamp: Stamp,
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
        let by_manifest: HashMap<&str, &Value> = meta["packages"].as_array().into_iter().flatten()
            .filter_map(|p| Some((p["manifest_path"].as_str()?, p)))
            .collect();
        let mut raw = Vec::new();
        for message in output.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()) {
            if message["reason"] != "compiler-artifact" { continue; }
            let manifest = message["manifest_path"].as_str().ok_or("unknown Cargo manifest")?;
            let package = by_manifest.get(manifest).copied().ok_or("unknown Cargo manifest")?;
            if !package["source"].is_null() { continue; }
            let name = package["name"].as_str().ok_or("missing package name")?.to_string();
            let image = message["executable"].as_str().or_else(|| message["filenames"][0].as_str())
                .ok_or("missing Cargo artifact")?;
            let image = resolved(Path::new(image));
            let fresh = message["fresh"] != false;
            raw.push((image, fresh, message, name));
        }
        let stamps: Vec<Option<Stamp>> = if raw.len() <= 2 {
            raw.iter().map(|(img, _, _, _)| stamp(img)).collect()
        } else {
            let mut slots: Vec<Option<Stamp>> = vec![None; raw.len()];
            let queue = std::sync::Mutex::new(0..raw.len());
            let out = std::sync::Mutex::new(&mut slots);
            let workers = 6.min(raw.len());
            std::thread::scope(|s| {
                for _ in 0..workers {
                    s.spawn(|| loop {
                        let Some(i) = queue.lock().unwrap_or_else(|e| e.into_inner()).next() else { break };
                        let st = stamp(&raw[i].0);
                        out.lock().unwrap_or_else(|e| e.into_inner())[i] = st;
                    });
                }
            });
            slots
        };
        raw.into_iter().zip(stamps).map(|((image, fresh, message, package), s)| {
            let s = s.ok_or_else(|| format!("{}: cannot read artifact", image.display()))?;
            let hash = s.hash.clone();
            Ok(Self { image, hash, stamp: s, fresh, message, package })
        }).collect()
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
