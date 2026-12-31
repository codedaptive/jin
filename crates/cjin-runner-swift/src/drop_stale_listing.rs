use crate::{Package, Swift};

impl Swift<'_> {
    pub(crate) fn drop_stale_listing(&self, swift: &str, package: Package) -> Result<Package, cjin_runner::StepFault> {
        let rows: Vec<_> = self.covers.lock().unwrap_or_else(|e| e.into_inner()).iter()
            .filter(|((root, _), _)| root == &package.root)
            .flat_map(|(_, (members, _))| members.iter().cloned()).collect();
        if cjin_runner::rows_current(self.ctx.evaluator, &rows) {
            return Ok(package);
        }
        self.packages.lock().unwrap_or_else(|e| e.into_inner()).remove(&package.root);
        self.listings.lock().unwrap_or_else(|e| e.into_inner()).remove(&package.root);
        self.built.lock().unwrap_or_else(|e| e.into_inner()).remove(&package.root);
        self.covers.lock().unwrap_or_else(|e| e.into_inner()).retain(|(root, _), _| root != &package.root);
        let folders: std::collections::BTreeSet<_> = package.targets.iter().filter(|t| t.test)
            .map(|t| t.folder.as_str()).collect();
        self.placed.lock().unwrap_or_else(|e| e.into_inner()).retain(|(folder, _), _| !folders.contains(folder.as_str()));
        self.unplaced_holders.lock().unwrap_or_else(|e| e.into_inner()).retain(|id, _| {
            !id.split_once(':').and_then(|(_, rest)| rest.split_once("/::"))
                .is_some_and(|(folder, _)| folders.contains(folder))
        });
        self.package_at(swift, &package.root, &package.root)
    }
}
