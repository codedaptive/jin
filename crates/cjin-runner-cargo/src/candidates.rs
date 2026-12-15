//! A target path is a build request only. Cargo must report the image before it can supply any proof.
use super::{Cargo, artifacts::Artifacts, snapshot::resolved};
use serde_json::Value;
use std::path::Path;

impl Artifacts {
    /// Index unique workspace programs outside the configured roots. Never infer a release or intermediate image.
    pub(super) fn candidates(&mut self, runner: &Cargo, meta: &Value, target: &Path) {
        let Some(members) = meta["workspace_members"].as_array() else { return };
        let debug = resolved(target).join("debug");
        let mut programs = std::collections::BTreeMap::new();
        for pkg in meta["packages"].as_array().into_iter().flatten().filter(|p| members.contains(&p["id"])) {
            let Some(manifest) = pkg["manifest_path"].as_str().map(Path::new) else { continue };
            let Some(root) = manifest.parent().and_then(|dir| dir.strip_prefix(runner.ctx.evaluator.top()).ok()) else { continue };
            let root = root.to_string_lossy().replace('\\', "/");
            for t in pkg["targets"].as_array().into_iter().flatten() {
                let Some(name) = t["name"].as_str() else { continue };
                let Some(kind @ ("bin" | "example")) = t["kind"][0].as_str() else { continue };
                let dir = if kind == "example" { debug.join("examples") } else { debug.clone() };
                let path = dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
                let configured = runner.ctx.config.runners.iter().any(|r| r.kind == "cargo" && r.roots.iter().any(|t| t.path == root));
                let requested = (!configured).then(|| format!("{root}/{kind}/{name}"));
                programs.entry(path).and_modify(|p| *p = None).or_insert(requested);
            }
        }
        self.candidates.extend(programs.into_iter().filter_map(|(path, program)| Some((path, program?))));
    }

    /// A bundle probe is incidental only beside a program, never for the directory's membership.
    pub(super) fn bundle_probe(&self, file: &Path) -> bool {
        let images = self.files.iter().filter_map(|(path, (_, producer))| producer.program.as_ref().map(|_| path));
        images.chain(self.candidates.keys()).any(|image| image.parent().is_some_and(|dir| {
            dir == file || (file == dir.join("Info.plist") && !file.exists())
        }))
    }
}
