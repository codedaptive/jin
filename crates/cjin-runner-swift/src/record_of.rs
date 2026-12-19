use crate::{Built, Package, Record, Swift};

impl Swift<'_> {
    pub(crate) fn record_of(&self, swift: &str, package: &Package) -> Result<Record, String> {
        let pins = self.ctx.evaluator.top().join(&package.root).join("Package.resolved");
        let mut record = Record {
            manifest: crate::manifest_hash(self.ctx.evaluator.top(), &package.root),
            resolved: std::fs::read(pins).map(|bytes| cjin_rows::program_hash(&bytes)).unwrap_or_default(),
            ..Default::default()
        };
        for target in &package.targets {
            let files = self.covered(swift, package, &target.name)?.into_iter()
                .map(|row| (format!("{}:{}", row.kind, row.name), row.hash)).collect();
            record.targets.insert(target.name.clone(), Built { module: target.module.clone(), files });
        }
        Ok(record)
    }
}
