// codechi:test zut
use super::*;

#[test]
fn only_missing_or_unreadable_prior_worktree_members_are_marked() {
    let current = [String::from("dep/local")].into();
    for (kind, file, expected) in [
        (WT, "Package.resolved", "-"),
        (WT, "target/denied", "unreadable:"),
        (WT, "dep/local", "hash"),
        (WT, "src/lib.rs", "hash"),
        (WT, "src/main.rs", "hash"),
        (cjin_rows::STAT, "Package.resolved", "hash"),
    ] {
        let mut members = [Row::new(kind, file, "hash")];
        mark_absent_members(&mut members, &current, |name| match name {
            "Package.resolved" => Some("-".into()),
            "target/denied" => Some("unreadable:".into()),
            "src/main.rs" => Some("f".into()),
            _ => None,
        });
        assert_eq!(members[0].hash, expected, "{kind} {file}");
    }
}
