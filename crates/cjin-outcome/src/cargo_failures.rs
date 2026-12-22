use crate::count_before::count_before;

pub fn cargo_failures(code: Option<i32>, output: &str, names: &[&str]) -> Vec<Option<(String, String)>> {
    let own = crate::join_glued::join_glued(crate::own_transcript::own_transcript(output), code);
    let failed = own.lines().filter_map(|line| line.strip_prefix("test result: "))
        .any(|summary| summary.starts_with("FAILED.") && count_before(summary, "failed") > 0);
    if code != Some(101) || !failed {
        return vec![None; names.len()];
    }
    crate::own_failures::own_failures(&own, names)
}
