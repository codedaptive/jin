use std::collections::BTreeSet;

pub(crate) fn zone_code(paths: &[String], files: &[String], tests: &BTreeSet<String>) -> Vec<String> {
    files.iter().filter(|f| !tests.contains(*f) && paths.iter().any(|p| cjin_cases::path_within(p, f))).cloned().collect()
}
