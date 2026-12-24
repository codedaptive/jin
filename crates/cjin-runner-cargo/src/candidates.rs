use super::{Cargo, artifacts::Artifacts};
use cjin_runner::resolved;
use serde_json::Value;
use std::path::Path;

impl Artifacts {
    pub(super) fn candidates(&mut self, runner: &Cargo, meta: &Value, target: &Path) {
        let Some(members) = meta["workspace_members"].as_array() else { return };
        let mut programs = std::collections::BTreeMap::new();
        for pkg in meta["packages"].as_array().into_iter().flatten().filter(|p| members.contains(&p["id"])) {
            let Some(manifest) = pkg["manifest_path"].as_str().map(Path::new) else { continue };
            let Some(root) = manifest.parent().and_then(|dir| dir.strip_prefix(runner.ctx.evaluator.top()).ok()) else { continue };
            let root = root.to_string_lossy().replace('\\', "/");
            for t in pkg["targets"].as_array().into_iter().flatten() {
                let Some(name) = t["name"].as_str() else { continue };
                let Some(kind @ ("bin" | "example")) = t["kind"][0].as_str() else { continue };
                let dir = Path::new(if kind == "example" { "debug/examples" } else { "debug" });
                let path = dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
                let configured = runner.ctx.config.runners.iter().any(|r| r.kind == "cargo" && r.roots.iter().any(|t| t.path == root));
                let requested = (!configured).then(|| format!("{root}/{kind}/{name}"));
                programs.entry(path).and_modify(|p| *p = None).or_insert(requested);
            }
        }
        let product = runner.product_for_slot(target);
        for dir in std::iter::once(target).chain(product.as_deref()).map(resolved) {
            self.candidates.extend(programs.iter().filter_map(|(path, program)| Some((dir.join(path), program.clone()?))));
        }
    }

    /// A bundle probe is incidental only beside a program, never for the directory's membership.
    pub(super) fn bundle_probe(&self, file: &Path) -> bool {
        let images = self.files.iter().filter_map(|(path, (_, producer))| producer.program.as_ref().map(|_| path));
        images.chain(self.candidates.keys()).any(|image| image.parent().is_some_and(|dir| {
            dir == file || (file == dir.join("Info.plist") && !file.exists())
        }))
    }
}
