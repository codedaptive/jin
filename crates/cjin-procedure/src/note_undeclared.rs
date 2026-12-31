use crate::{prove::Run, Declared};
use cjin_report::Report;
use std::collections::{BTreeMap, BTreeSet};

impl Run<'_> {
    pub(crate) fn note_undeclared(
        &mut self, mut undeclared: BTreeMap<String, BTreeSet<String>>, held: BTreeSet<String>,
        unplaced: &BTreeSet<String>, without_level: &BTreeMap<String, Declared>, report: &mut Report,
    ) {
        let quiet = undeclared.keys().filter(|f| !f.ends_with('/') && self.scope.admits(f, None) && !self.scope.touches(f)).count();
        for holder in held {
            undeclared.entry(holder).or_default();
        }
        crate::note_without_level::note_without_level(
            &undeclared, unplaced, without_level, &self.world.config.levels, &mut self.named, &mut report.findings,
        );
        self.scope.undeclared.extend(undeclared.into_keys());
        if quiet > 0 {
            report.findings.push(format!("{quiet} test files declare no level; the change does not reach them."));
        }
    }
}
