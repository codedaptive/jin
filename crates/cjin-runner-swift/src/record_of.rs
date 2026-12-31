use crate::{Built, Package, Record, Swift};

impl Swift<'_> {
    pub(crate) fn record_of(&self, swift: &str, package: &Package, end: Option<std::time::Instant>) -> Result<(Record, crate::Untracked), String> {
        let mut untracked = crate::Untracked::new();
        let pins = self.ctx.evaluator.top().join(&package.root).join("Package.resolved");
        let mut record = Record {
            manifest: crate::manifest_hash(self.ctx.evaluator.top(), &package.root),
            resolved: std::fs::read(pins).map(|bytes| cjin_rows::program_hash(&bytes)).unwrap_or_default(),
            products: package.products.iter().cloned().collect(),
            ..Default::default()
        };
        for target in &package.targets {
            let (rows, extra) = self.covered(swift, package, &target.name, end)?;
            if !extra.is_empty() {
                untracked.insert(target.name.clone(), extra);
            }
            let files = rows.into_iter()
                .map(|row| (format!("{}:{}", row.kind, row.name), row.hash)).collect();
            record.targets.insert(target.name.clone(), Built { module: target.module.clone(), files });
        }
        Ok((record, untracked))
    }
}
