use crate::{once::once, Package, Swift, Target};
use cjin_rows::Row;
use std::collections::BTreeSet;

impl Swift<'_> {
    pub(crate) fn covers_of(
        &self, swift: &str, package: &Package, target: &Target, end: Option<std::time::Instant>,
    ) -> Result<(Vec<Row>, BTreeSet<String>), String> {
        once(&self.covers, (package.root.clone(), target.name.clone()), || {
            let (mut members, extra) = self.covered(swift, package, &target.name, end)?;
            members.extend(self.listed(target));
            Ok((members, extra))
        })
    }
}
