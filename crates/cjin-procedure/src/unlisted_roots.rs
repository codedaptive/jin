use crate::left_out_paths::LeftOutPaths;
use cjin_cases::RunnerConfig;
use std::collections::BTreeSet;

pub(crate) fn unlisted_roots(
    runners: &[RunnerConfig], paths: &LeftOutPaths, listed: &BTreeSet<String>, refused: &BTreeSet<String>, scope: Option<&[String]>,
) -> Vec<String> {
    let walked = crate::walked_roots::walked_roots(runners, &paths.left_out, &paths.folders, scope);
    walked.into_iter().filter(|root| !listed.contains(root) && !refused.contains(root)).collect()
}
