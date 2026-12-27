use super::{home::Home, package_of::package_of, Cargo};

impl Cargo<'_> {
    pub(super) fn rebuild_once(&self, root: &str, what: &str, reason: &str) -> Result<(), cjin_runner::StepFault> {
        if !self.rebuilt.lock().unwrap_or_else(|e| e.into_inner()).insert(root.to_owned()) {
            return Ok(());
        }
        let manifest = self.ctx.evaluator.top().join(root).join("Cargo.toml");
        let (listed, workspace) = match self.home_of(root)? {
            Home::Root => (root.to_owned(), self.workspace_of(root)?),
            Home::Built { root, workspace, .. } => (root, workspace),
            Home::Unknown => return Ok(()),
        };
        let meta = self.workspace_meta(&listed).inspect_err(|_| self.carry_meta_fault(&listed, root))?;
        let (name, _) = package_of(&meta, &manifest)
            .ok_or_else(|| format!("{root}: no package of the workspace has its manifest there"))?;
        self.unpend_cache(&workspace);
        self.clean_packages(&workspace, &self.ctx.evaluator.top().join(listed).join("Cargo.toml").to_string_lossy(), &[name.to_owned()], reason)
            .inspect_err(|_| self.bound_faults.move_to(&super::fault_key::fault_key(&workspace), &[root.to_owned()]))?;
        self.builds.lock().unwrap_or_else(|e| e.into_inner()).remove(root);
        self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(format!(
            "cargo: the dep-info Cargo wrote for {what} was gone, so Jin built {root} again{} (rule 11.10).",
            if self.reads.is_some() { ", traced" } else { "" }
        ));
        Ok(())
    }
}
