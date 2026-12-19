use std::collections::BTreeSet;

pub(crate) fn set_aside(rel: &str, tracked: &BTreeSet<String>) -> bool {
    let path = rel.trim_end_matches('/');
    !super::has_tracked(path, tracked) && cjin_rows::is_build_output(&format!("{path}/"), tracked)
}

#[cfg(test)]
#[path = "set_aside_tests.rs"]
mod set_aside_tests;
