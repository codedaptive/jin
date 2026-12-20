use crate::count_before::count_before;

pub(crate) fn cargo_summary_matches(code: Option<i32>, summary: &str, passed: usize, failed: usize) -> Result<(), String> {
    let reported_pass = count_before(summary, "passed") as usize;
    let reported_fail = count_before(summary, "failed") as usize;
    let (exit, word) = if failed == 0 { (0, "ok.") } else { (101, "FAILED.") };
    if code == Some(exit) && reported_pass == passed && reported_fail == failed && summary.starts_with(word) {
        return Ok(());
    }
    let status = code.map_or_else(|| "no exit code".into(), |c| format!("exit code {c}"));
    Err(format!("libtest summary mismatch: {reported_pass} passed, {reported_fail} failed, {status}; Jin counted {passed} passed, {failed} failed"))
}

#[cfg(test)]
#[path = "cargo_summary_matches_tests.rs"]
mod tests;
