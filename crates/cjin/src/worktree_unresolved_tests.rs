// codechi:test zut
use crate::worktree_unresolved::worktree_unresolved;
use cjin_evaluator::SetupFault;

#[test]
fn worktree_unresolved_formats_causes_in_order() {
    for (case, faults, expected) in [
        (
            "one fault",
            vec![SetupFault::WorktreeUnresolved { folder: "/first".into(), error: "denied".into() }],
            "4:/first: denied\ntool fault: worktree-unresolved; slower path: The same command from the worktree opened by its real path",
        ),
        (
            "two faults in order",
            vec![
                SetupFault::WorktreeUnresolved { folder: "/second".into(), error: "missing".into() },
                SetupFault::WorktreeUnresolved { folder: "/first".into(), error: "denied".into() },
            ],
            "4:/second: missing\n/first: denied\ntool fault: worktree-unresolved; slower path: The same command from the worktree opened by its real path",
        ),
    ] {
        assert_eq!(worktree_unresolved(faults), expected, "{case}");
    }
}
