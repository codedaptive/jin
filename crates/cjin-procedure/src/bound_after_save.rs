use crate::left_out_paths::LeftOutPaths;
use crate::Proved;
use cjin_cases::RunnerConfig;
use cjin_report::{Report, StopKind};
use std::collections::BTreeSet;

pub fn bound_after_save(
    runners: &[RunnerConfig], left_out: BTreeSet<String>, folders: BTreeSet<String>, listed: &BTreeSet<String>,
    refused: &BTreeSet<String>, scope: Option<Option<&[String]>>, reason: &str, proved: &Proved, report: &mut Report,
) {
    let paths = LeftOutPaths { left_out, folders, ..LeftOutPaths::default() };
    let roots = match scope {
        Some(scope) => crate::unlisted_roots::unlisted_roots(runners, &paths, listed, refused, scope),
        None => {
            report.bound_left_unknown = true;
            Vec::new()
        }
    };
    let saved = crate::saved_work::saved_work(proved.listings_saved, &report.ran);
    crate::stop_ending::stop_ending(StopKind::Bound, reason, &roots, proved.launched, 0, saved, report);
}
