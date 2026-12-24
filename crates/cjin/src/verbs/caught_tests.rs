// codechi:test zut
#[test]
fn caught() {
    let cases: [(&str, fn() -> i32, i32); 4] = [
        ("zero", || 0, 0),
        ("seven", || 7, 7),
        ("panic", || panic!("boom"), 4),
        (
            "set-up fault",
            || std::panic::resume_unwind(Box::new(crate::context::SetupFailed(
                "4:/no-such-top/jin: gone\ntool fault: worktree-unresolved; slower path: The same command from the worktree opened by its real path".into(),
            ))),
            4,
        ),
    ];
    for (label, run, expected) in cases {
        assert_eq!(super::caught::caught(run), expected, "{label}");
    }
}

