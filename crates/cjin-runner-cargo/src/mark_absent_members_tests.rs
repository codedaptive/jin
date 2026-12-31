use super::*;

#[test]
fn only_missing_prior_worktree_members_are_marked_absent() {
    let current = [String::from("dep/local")].into();
    for (kind, file, expected) in [
        (WT, "Package.resolved", ABSENT),
        (WT, "dep/local", "hash"),
        (WT, "src/lib.rs", "hash"),
        (cjin_rows::STAT, "Package.resolved", "hash"),
    ] {
        let mut members = [Row::new(kind, file, "hash")];
        mark_absent_members(&mut members, &current, |name| name != "src/lib.rs");
        assert_eq!(members[0].hash, expected, "{kind} {file}");
    }
}
