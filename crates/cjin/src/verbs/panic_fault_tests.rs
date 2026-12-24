// codechi:test zut
use std::any::Any;

#[test]
fn panic_fault() {
    let cases: [(&str, Box<dyn Any + Send>, &str); 4] = [
        (
            "static str",
            Box::new("boom"),
            "4:boom\ntool fault: internal; slower path: the tests run by their own tool, without Jin",
        ),
        (
            "String",
            Box::new(String::from("lost")),
            "4:lost\ntool fault: internal; slower path: the tests run by their own tool, without Jin",
        ),
        (
            "non-string",
            Box::new(42i32),
            "4:a panic with no message\ntool fault: internal; slower path: the tests run by their own tool, without Jin",
        ),
        (
            "set-up fault",
            Box::new(crate::context::SetupFailed("4:/no-such-top/jin: gone\ntool fault: worktree-unresolved; slower path: The same command from the worktree opened by its real path".into())),
            "4:/no-such-top/jin: gone\ntool fault: worktree-unresolved; slower path: The same command from the worktree opened by its real path",
        ),
    ];
    for (label, payload, expected) in cases {
        assert_eq!(crate::verbs::panic_fault::panic_fault(&*payload), expected, "{label}");
    }
}
