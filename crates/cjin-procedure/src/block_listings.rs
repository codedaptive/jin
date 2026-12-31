use crate::prove::Run;
use crate::unlistable_finding::unlistable_finding;
use cjin_report::Report;
use std::collections::{BTreeMap, BTreeSet};

impl Run<'_> {
    pub(crate) fn block_listings(
        blocked: &mut BTreeMap<String, String>, named: &mut BTreeSet<String>,
        id: &str, sources: &[(String, String)], report: &mut Report,
    ) {
        for (source, why) in sources {
            blocked.entry(id.to_owned()).or_insert_with(|| source.clone());
            if !named.insert(source.clone()) {
                continue;
            }
            let finding = unlistable_finding(id, source, why);
            if report.stop_line.as_ref() != Some(&finding) && !report.findings.contains(&finding) {
                report.findings.push(finding);
            }
        }
    }
}
