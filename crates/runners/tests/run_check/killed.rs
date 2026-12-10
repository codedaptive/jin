use super::support::{check, TempDir};
use checks::Kind;
use receipts::Verdict;

#[test]
fn a_killed_run_that_printed_a_broken_line_is_broken_with_it() {
    let dir = TempDir::new();
    let mut check = check(
        Kind::Command,
        None,
        &["sh", "-c", "printf '   the build cache is locked\n'; kill -KILL $$"],
    );
    check.broken_when.push("the build cache is locked".into());

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Broken, "{}", result.outcome.reason);
    assert_eq!(result.outcome.reason, "the build cache is locked");
}
