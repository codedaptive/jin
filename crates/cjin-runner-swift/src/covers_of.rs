use crate::{once::once, Package, Swift, Target};
use cjin_rows::Row;
use std::collections::BTreeSet;

impl Swift<'_> {
    pub(crate) fn covers_of(
        &self, swift: &str, package: &Package, target: &Target,
    ) -> Result<(Vec<Row>, BTreeSet<String>), cjin_runner::StepFault> {
        once(&self.covers, (package.root.clone(), target.name.clone()), || {
            let (mut members, extra) = self.covered(swift, package, &target.name)?;
            members.extend(self.listed(target));
            Ok((members, extra))
        })
    }
}
