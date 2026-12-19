use super::not_yet_known::not_yet_known;
use super::{Decision, Run};
use crate::known::Known;
use cjin_nodes::ROOT;
use cjin_report::Report;
use std::collections::{BTreeMap, BTreeSet};

impl Run<'_> {
    pub(crate) fn plan(&self, report: &mut Report, unlistable: &BTreeMap<(String, String), String>, known: &BTreeMap<String, Known>) {
        let mut named = BTreeSet::new();
        let reached = |file: &String| self.scope.guessed.contains(file) || self.scope.reach.values().any(|r| r.tests.contains_key(file));
        let touched: BTreeSet<String> = self.scope.touched_undeclared().into_iter().filter(reached)
            .filter(|f| !known.contains_key(f) && !self.undeclared(f, known)).collect();
        for (id, level) in &self.order {
            let Some(Decision::Picked(picked)) = self.decided.get(&(id.clone(), level.clone())) else { continue };
            if let Some(why) = unlistable.get(&(id.clone(), level.clone())) {
                report.planned.push(format!("{id} {level}: {why}"));
                continue;
            }
            let before = report.planned.len();
            if let Some(all) = &picked.all {
                report.planned.push(format!("{id} {level}: every test ({all})"));
                if self.scope.wide.is_some() {
                    continue;
                }
            }
            let declared = |file: &&String| self.scope.declared.contains_key(*file);
            for (file, why) in picked.files.iter().filter(|(file, _)| declared(file)) {
                report.planned.push(format!("{id} {level}: the tests in {file} ({})", why.join(", ")));
            }
            let mut unknown = Vec::new();
            for (file, why) in picked.files.iter().chain(&picked.uncertain).filter(|(file, _)| !declared(file)) {
                match known.get(file) {
                    _ if self.undeclared(file, known) => {
                        report.planned.push(format!("{id} {level}: the tests in {file}, which declares no level ({})", why.join(", ")));
                        if named.insert(file) {
                            report.findings.push(self.scope.level_line(self.world.top, file, &self.world.config.levels));
                        }
                    }
                    Some(Known::Product) if self.scope.owns_product(id, level, file) => {
                        report.planned.push(format!("{id} {level}: the tests inside product code in {file} ({})", why.join(", ")));
                    }
                    Some(_) => {}
                    None => unknown.push(file.as_str()),
                }
            }
            if !unknown.is_empty() {
                report.planned.push(not_yet_known(id, level, &unknown));
            }
            for (file, why) in picked.uncertain.iter().filter(|(file, _)| declared(file)) {
                report.planned.push(format!("{id} {level}: the tests in {file} no earlier run saw read the change ({})", why.join(", ")));
            }
            for (test, why) in &picked.ids {
                report.planned.push(format!("{id} {level}: {test}, if it is a test of this level ({})", why.join(", ")));
            }
            if report.planned.len() == before {
                let mine: Vec<&str> = touched.iter().filter(|file| match self.scope.zone_of(file) {
                    Some(zone) => zone == *id,
                    None => id == ROOT,
                }).map(String::as_str).collect();
                if mine.is_empty() {
                    report.planned.push(format!("{id} {level}: no test; the change reaches none at this level."));
                } else {
                    report.planned.push(not_yet_known(id, level, &mine));
                }
            }
        }
        if !self.decided.is_empty() {
            report.findings.push("--plan lists nothing and builds nothing: stored results are judged when the tests are listed.".into());
        }
    }
}
