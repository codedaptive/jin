use super::{build_cargo, dep_info_gone::dep_info_gone, package_of::package_of, workspace_meta::workspace_of, Cargo, CargoBuild};
use std::path::Path;

impl Cargo<'_> {
    pub(super) fn build_with_dep_info(&self, root: &str) -> Result<CargoBuild, String> {
        {
            let _shared = self.access.read().unwrap_or_else(|e| e.into_inner());
            let build = build_cargo(self, root)?;
            if dep_info_gone(&build, Path::is_file).is_none() {
                return Ok(build);
            }
        }
        let _exclusive = self.access.write().unwrap_or_else(|e| e.into_inner());
        if self.rebuilt.lock().unwrap_or_else(|e| e.into_inner()).insert(root.to_owned()) {
            let manifest = self.ctx.evaluator.top().join(root).join("Cargo.toml");
            let meta = self.workspace_meta(root)?;
            let (name, _) = package_of(&meta, &manifest)
                .ok_or_else(|| format!("{root}: no package of the workspace has its manifest there"))?;
            let workspace = workspace_of(self, root);
            self.clean_packages(&workspace, &workspace.join("Cargo.toml").to_string_lossy(), &[name.to_owned()])?;
            self.builds.lock().unwrap_or_else(|e| e.into_inner()).remove(root);
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(format!(
                "cargo: the dep-info Cargo wrote for {root}'s harness was gone, so Jin built {root} again{} (rule 11.10).",
                if self.reads.is_some() { ", traced" } else { "" }
            ));
        }
        let mut build = build_cargo(self, root)?;
        if let Some(why) = dep_info_gone(&build, Path::is_file) {
            build.unknown = Some(format!("{why}. Dep-info is still gone after Cargo built {root} again, so what it was built from is unknown."));
        }
        Ok(build)
    }
}
