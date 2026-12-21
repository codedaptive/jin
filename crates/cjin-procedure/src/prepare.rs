use crate::prove::Run;
use crate::select::Selection;
use crate::spare::spare;
use crate::stored::{stored, Stored};
use cjin_cases::TestCase;
use cjin_nodes::ROOT;
use cjin_report::Report;
use std::collections::{BTreeMap, BTreeSet};

impl Run<'_> {
    pub(crate) fn prepare(&mut self, id: &str, level: &str, picked: &Selection, report: &mut Report) -> Result<Stored, String> {
        let key = (id.to_string(), level.to_string());
        let changed = self.scope.changed.get(&key).cloned().unwrap_or_default();
        let (mut cases, doubtful) = self.cases(id, level, picked, report)?;
        let have: BTreeSet<String> = cases.iter().chain(&doubtful).map(|(case, _)| case.id.clone()).collect();
        let mut elsewhere = BTreeSet::new();
        for (test, why) in &picked.ids {
            if have.contains(test) || !why.iter().any(|w| w.starts_with(crate::failing::STORED)) {
                continue;
            }
            if crate::listed_elsewhere::listed_elsewhere(&self.listed, test, &|entry| entry.belongs_to(&self.scope, id, level)) {
                elsewhere.insert(test.clone());
                continue;
            }
            if let Some(case) = self.world.config.runners.iter().find_map(|runner| TestCase::parse(test, runner)) {
                cases.push((case, why.clone()));
            }
        }
        let mut dropped = self.dropped(id, level, picked, &changed, &have)?;
        dropped.ids.extend(elsewhere);
        report.findings.extend(dropped.lines);
        cases.extend(dropped.cases);
        let doubtful_ids: BTreeSet<String> = doubtful.iter().map(|(case, _)| case.id.clone()).collect();
        cases.extend(doubtful);
        let files: BTreeMap<String, String> = self.files_of().into_iter().map(|(t, f)| (t.to_string(), f.to_string())).collect();
        let undeclared = self.undeclared_cases();
        let (wide, local): (Vec<_>, Vec<_>) = cases.into_iter().partition(|(case, _)| id != ROOT && undeclared.contains(&case.id));
        let mut stored = stored(self.world, &self.scope, id, level, &changed, local, &files, true)?;
        if !wide.is_empty() {
            let wide = crate::stored::stored(self.world, &self.scope, ROOT, level, &changed, wide, &files, true)?;
            stored.prior.extend(wide.prior);
            stored.holding.extend(wide.holding);
            stored.answered.extend(wide.answered);
            stored.to_run.extend(wide.to_run);
            stored.estimates.extend(wide.estimates);
            stored.rows.extend(wide.rows);
            stored.candidates.extend(wide.candidates);
            stored.claims.extend(wide.claims);
            stored.left_out.extend(wide.left_out);
        }
        stored.dropped = dropped.ids;
        if !self.scope.full {
            spare(self.world, &mut stored, &doubtful_ids, &changed.files)?;
            stored.spared.extend(self.spared.remove(&key).unwrap_or_default());
        }
        if self.scope.wide.is_some() {
            let first = crate::changed_tests::changed_tests(&self.scope, &stored.to_run, &self.files_of());
            crate::changed_tests_first::changed_tests_first(&mut stored.to_run, &mut stored.estimates, &first);
        }
        Ok(stored)
    }
}
