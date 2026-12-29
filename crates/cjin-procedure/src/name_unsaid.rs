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
        splice_held(report, held);
        for line in unheld {
            report.add_finding(line);
        }
    }
}

fn splice_held(report: &mut Report, held: BTreeMap<usize, Vec<String>>) {
    for (at, lines) in held.into_iter().rev() {
        for (slot, _) in &mut report.held_endings {
            if *slot > at {
                *slot += lines.len();
            }
        }
        report.findings.splice(at + 1..at + 1, lines);
    }
}

#[cfg(test)]
#[path = "name_unsaid_tests.rs"]
mod tests;
