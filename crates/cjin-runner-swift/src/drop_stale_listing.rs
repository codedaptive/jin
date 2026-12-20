use crate::{Package, Swift};

impl Swift<'_> {
    pub(crate) fn drop_stale_listing(&self, package: &Package) {
        let rows: Vec<_> = self.covers.lock().unwrap_or_else(|e| e.into_inner()).iter()
            .filter(|((root, _), _)| root == &package.root)
            .flat_map(|(_, (members, _))| members.iter().cloned()).collect();
        if !rows.iter().any(|row| self.ctx.evaluator.current(row) != row.hash) {
            return;
        }
        self.listings.lock().unwrap_or_else(|e| e.into_inner()).remove(&package.root);
        self.covers.lock().unwrap_or_else(|e| e.into_inner()).retain(|(root, _), _| root != &package.root);
        let mut placed = self.placed.lock().unwrap_or_else(|e| e.into_inner());
        for target in &package.targets {
            placed.remove(&target.folder);
        }
    }
}
