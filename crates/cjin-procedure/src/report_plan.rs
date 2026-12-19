use crate::between::between;
use crate::prove::{Decision, Run};
use crate::unknown_root::unknown_root;
use cjin_report::Report;
use std::collections::{btree_map::Entry, BTreeMap, BTreeSet};

type Listings = BTreeMap<String, Option<(String, bool)>>;

impl Run<'_> {
    pub(crate) fn report_plan(&self, report: &mut Report) -> Result<(), String> {
        report.plan = true;
        let known = self.known(&self.undeclared_planned(), self.ask.include_ignored)?;
        let mut seen = BTreeSet::new();
        let mut listings = BTreeMap::new();
        let mut blocked = BTreeSet::new();
        for key @ (id, _) in &self.order {
            let Some(Decision::Picked(picked)) = self.decided.get(key) else { continue };
            let node = listings.entry(id).or_default();
            for (runner, root, target) in self.needed(id, picked) {
                let Some((line, failed)) = self.unknown_target(id, &runner, &root, &target, node)? else { continue };
                if seen.insert(line.clone()) {
                    report.findings.push(line);
                }
                if failed {
                    blocked.insert(key.clone());
                }
            }
        }
        self.plan(report, &known, &blocked);
        if !self.decided.is_empty() {
            report.size = Some(self.plan_size()?);
        }
        Ok(())
    }

    fn unknown_target(&self, id: &str, runner: &str, root: &str, target: &str, listings: &mut Listings) -> Result<Option<(String, bool)>, String> {
        let mut finding = None;
        for path in between(root, target) {
            let answer = match listings.entry(format!("{runner}:{path}")) {
                Entry::Occupied(entry) => entry.into_mut(),
                Entry::Vacant(entry) => {
                    let answer = unknown_root(self.world, id, entry.key())?;
                    entry.insert(answer)
                }
            };
            let Some((line, failed)) = answer else { return Ok(None) };
            if finding.is_none() || *failed {
                finding = Some((line.clone(), *failed));
            }
        }
        Ok(finding)
    }
}
