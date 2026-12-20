use super::{package_of::package_of, workspace_meta::workspace_of, Cargo};

impl Cargo<'_> {
    pub(super) fn rebuild_once(&self, root: &str, what: &str, reason: &str) -> Result<(), String> {
        if !self.rebuilt.lock().unwrap_or_else(|e| e.into_inner()).insert(root.to_owned()) {
            return Ok(());
        }
        let manifest = self.ctx.evaluator.top().join(root).join("Cargo.toml");
        let meta = self.workspace_meta(root)?;
        let (name, _) = package_of(&meta, &manifest)
            .ok_or_else(|| format!("{root}: no package of the workspace has its manifest there"))?;
        let workspace = workspace_of(self, root);
        self.clean_packages(&workspace, &workspace.join("Cargo.toml").to_string_lossy(), &[name.to_owned()], reason,
            cjin_runner::build_limit())?;
        self.builds.lock().unwrap_or_else(|e| e.into_inner()).remove(root);
        self.doc_builds.lock().unwrap_or_else(|e| e.into_inner()).remove(root);
        self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(format!(
            "cargo: the dep-info Cargo wrote for {what} was gone, so Jin built {root} again{} (rule 11.10).",
            if self.reads.is_some() { ", traced" } else { "" }
        ));
        Ok(())
    }
}
