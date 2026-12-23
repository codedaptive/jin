pub(super) fn kept(report: &cjin_report::Report, cause: Option<&str>) -> bool {
    cause.is_none() && !report.findings.iter().any(|line| crate::save_failed::save_failed(line))
}

#[cfg(test)]
#[path = "kept_tests.rs"]
mod tests;
