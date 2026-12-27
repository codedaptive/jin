use crate::prove::Run;
use crate::unreadable_lines::unreadable_lines;
use cjin_nodes::ROOT;
use cjin_report::Report;
use std::collections::BTreeMap;

impl Run<'_> {
    pub(crate) fn name_unsaid(&mut self, report: &mut Report) {
        let test_files = self.files_of().into_values().map(str::to_string).collect();
        let mut held: BTreeMap<usize, Vec<String>> = BTreeMap::new();
        let mut unheld = Vec::new();
        for (path, line) in unreadable_lines(&report.ran, &test_files, &self.unreadable_files, &mut self.unreadable_named, |_| true) {
            let zone = self.scope.zone_of(&path);
            let holder = zone.as_deref().unwrap_or(ROOT);
            let at = self.unreadable_holders.iter().find(|(id, _)| id == holder)
                .and_then(|(_, finding)| report.findings.iter().rposition(|said| said == finding));
            match at {
                Some(at) => held.entry(at).or_default().push(line),
                None => unheld.push(line),
            }
        }
        for (at, lines) in held.into_iter().rev() {
            report.findings.splice(at + 1..at + 1, lines);
        }
        for line in unheld {
            report.add_finding(line);
        }
    }
}
