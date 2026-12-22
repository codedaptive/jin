use crate::count_before::count_before;

pub(crate) fn summary_counts(code: Option<i32>, summary: &str, passed: usize, failed: usize) -> bool {
    code == Some(if failed == 0 { 0 } else { 101 })
        && count_before(summary, "passed") as usize == passed
        && count_before(summary, "failed") as usize == failed
        && summary.starts_with(if failed == 0 { "ok." } else { "FAILED." })
}
