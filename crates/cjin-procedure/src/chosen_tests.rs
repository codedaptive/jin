use crate::chosen_tests_struct::ChosenTests;
use crate::prove::Run;
use crate::selection::Selection;
use cjin_cases::TestCase;
use cjin_report::Report;
use std::collections::BTreeSet;

impl Run<'_> {
    pub(crate) fn chosen_tests(&mut self, id: &str, level: &str, picked: &Selection, report: &mut Report) -> Result<ChosenTests, String> {
        let (mut cases, doubtful) = self.cases(id, level, picked, report)?;
        let listed: BTreeSet<String> = cases.iter().chain(&doubtful).map(|(case, _)| case.id.clone()).collect();
        let mut elsewhere = BTreeSet::new();
        for (test, why) in &picked.ids {
            if listed.contains(test) || !why.iter().any(|w| w.starts_with(crate::failing::STORED)) {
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
        Ok(ChosenTests { listed, elsewhere, cases, doubtful })
    }
}
