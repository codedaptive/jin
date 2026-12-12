use super::libtest_line::libtest_line;
use crate::TestOutcome;

#[test]
fn reads_a_result_whole_or_paired_with_its_pending_name() {
    use TestOutcome::{Failed, Passed, Skipped};
    let rows = [
        ("nested pass", "test a ... test b ... ok", None, Some(("b", Passed)), Some("a")),
        ("nested failure", "test a ... test b ... FAILED", None, Some(("b", Failed)), Some("a")),
        ("nested start wins", "test a ... test b ... ", None, None, Some("b")),
        ("nearest start", "test a ... test b ... test c ... ignored", None, Some(("c", Skipped)), Some("b")),
        ("nested bench", "test a ... test sum ... bench:  1 ns/iter (+/- 0)", None, None, Some("a")),
        ("child text without delimiter", "test a ... test data ready", None, None, Some("a")),
        (
            "parent result after child start",
            "test git_vcs_process_cap::cap_child ... test git_vcs_refs::refs_under_an_empty_prefix_lists_every_ref ... ok",
            None,
            Some(("git_vcs_refs::refs_under_an_empty_prefix_lists_every_ref", Passed)),
            Some("git_vcs_process_cap::cap_child"),
        ),
        ("complete ok", "test a::b ... ok", None, Some(("a::b", Passed)), None),
        ("complete FAILED", "test a::b ... FAILED", None, Some(("a::b", Failed)), None),
        (
            "complete ignored with reason",
            "test a::b ... ignored, needs a database",
            None,
            Some(("a::b", Skipped)),
            None,
        ),
        ("complete line clears pending", "test a::c ... ok", Some("a::b"), Some(("a::c", Passed)), None),
        ("output glued after ok", "test a::b ... ok[CodeGraph builder]", None, Some(("a::b", Passed)), None),
        ("output glued after FAILED", "test a::b ... FAILED<output>", None, Some(("a::b", Failed)), None),
        ("okay reads as ok", "test a::b ... okay", None, Some(("a::b", Passed)), None),
        ("child text ending in ok is a start line", "test a::b ... child textok", None, None, Some("a::b")),
        ("bare okay is not a status", "okay", Some("a::b"), None, Some("a::b")),
        ("start line with child text", "test a::b ... item 07 PASS", None, None, Some("a::b")),
        ("start line with nothing after", "test a::b ... ", None, None, Some("a::b")),
        ("second start replaces pending", "test a::c ... child", Some("a::b"), None, Some("a::c")),
        ("bare ok completes", "ok", Some("a::b"), Some(("a::b", Passed)), None),
        ("bare FAILED completes", "  FAILED  ", Some("a::b"), Some(("a::b", Failed)), None),
        ("bare ignored with reason completes", "ignored, slow", Some("a::b"), Some(("a::b", Skipped)), None),
        ("bare status with nothing pending", "ok", None, None, None),
        ("bench line clears pending", "test sum ... bench:  120 ns/iter (+/- 4)", Some("a::b"), None, None),
        ("child output leaves pending", "idle check started", Some("a::b"), None, Some("a::b")),
    ];
    for (label, line, before, result, after) in rows {
        let mut pending = before.map(str::to_string);
        let read = libtest_line(line, &mut pending);
        assert_eq!(read, result.map(|(name, outcome)| (name.to_string(), outcome)), "{label}");
        assert_eq!(pending.as_deref(), after, "{label}");
    }
}
