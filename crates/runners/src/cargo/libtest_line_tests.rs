use super::libtest_line::libtest_line;
use crate::TestOutcome::{Failed, Passed, Skipped};

#[test]
fn reads_a_result_whole_or_paired_with_its_only_waiting_name() {
    let prior = ("a::b", (2, 1));
    let a = ("a", (4, 0));
    let b = ("b", (4, 1));
    let start = ("a::b", (4, 0));
    let rows = [
        ("nested pass", "test a ... test b ... ok", 4, vec![], Some(("b", Passed, (4, 1))), vec![a]),
        ("nested failure", "test a ... test b ... FAILED", 4, vec![], Some(("b", Failed, (4, 1))), vec![a]),
        ("nested starts", "test a ... test b ... ", 4, vec![], None, vec![a, b]),
        ("nearest start", "test a ... test b ... test c ... ignored", 4, vec![], Some(("c", Skipped, (4, 2))), vec![a, b]),
        ("nested bench", "test a ... test sum ... bench:  1 ns/iter (+/- 0)", 4, vec![], None, vec![a]),
        ("child text without delimiter", "test a ... test data ready", 4, vec![], None, vec![a]),
        (
            "parent result after child start",
            "test git_vcs_process_cap::cap_child ... test git_vcs_refs::refs_under_an_empty_prefix_lists_every_ref ... ok",
            5,
            vec![],
            Some(("git_vcs_refs::refs_under_an_empty_prefix_lists_every_ref", Passed, (5, 1))),
            vec![("git_vcs_process_cap::cap_child", (5, 0))],
        ),
        ("complete ok", "test a::b ... ok", 4, vec![], Some(("a::b", Passed, (4, 0))), vec![]),
        ("complete FAILED", "test a::b ... FAILED", 4, vec![], Some(("a::b", Failed, (4, 0))), vec![]),
        ("ignored with reason", "test a::b ... ignored, needs a database", 4, vec![], Some(("a::b", Skipped, (4, 0))), vec![]),
        ("complete keeps prior", "test a::c ... ok", 4, vec![prior], Some(("a::c", Passed, (4, 0))), vec![prior]),
        ("glued ok", "test a::b ... ok[CodeGraph builder]", 4, vec![], Some(("a::b", Passed, (4, 0))), vec![]),
        ("glued FAILED", "test a::b ... FAILED<output>", 4, vec![], Some(("a::b", Failed, (4, 0))), vec![]),
        ("okay reads as ok", "test a::b ... okay", 4, vec![], Some(("a::b", Passed, (4, 0))), vec![]),
        ("child text ending in ok", "test a::b ... child textok", 4, vec![], None, vec![start]),
        ("bare okay is not a status", "okay", 4, vec![prior], None, vec![prior]),
        ("start with child text", "test a::b ... item 07 PASS", 4, vec![], None, vec![start]),
        ("empty start", "test a::b ... ", 4, vec![], None, vec![start]),
        ("second start keeps both", "test a::c ... child", 4, vec![prior], None, vec![prior, ("a::c", (4, 0))]),
        ("ambiguous ok", "ok", 7, vec![a, b], None, vec![a, b]),
        ("bare ok", "ok", 4, vec![prior], Some(("a::b", Passed, (2, 1))), vec![]),
        ("bare FAILED", "  FAILED  ", 4, vec![prior], Some(("a::b", Failed, (2, 1))), vec![]),
        ("bare ignored with reason", "ignored, slow", 4, vec![prior], Some(("a::b", Skipped, (2, 1))), vec![]),
        ("bare status without start", "ok", 4, vec![], None, vec![]),
        ("bench keeps prior", "test sum ... bench:  120 ns/iter (+/- 4)", 4, vec![prior], None, vec![prior]),
        ("child output keeps prior", "idle check started", 4, vec![prior], None, vec![prior]),
    ];
    for (label, line, at, before, result, after) in rows {
        let mut waiting = before.into_iter().map(|(name, seen)| (name.to_owned(), seen)).collect();
        let read = libtest_line(line, at, &mut waiting);
        assert_eq!(read, result.map(|(name, outcome, seen)| (name.to_owned(), outcome, seen)), "{label}");
        let names: Vec<_> = waiting.iter().map(|(name, seen)| (name.as_str(), *seen)).collect();
        assert_eq!(names, after, "{label}");
    }
}
