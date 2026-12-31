// codechi:test zut

#[test]
fn told_ending() {
    let told: &dyn Fn(usize) -> Option<String> =
        &|ended| crate::stop_line::stop_line(&std::sync::atomic::AtomicBool::new(false), ended);
    let silent: &dyn Fn(usize) -> Option<String> = &|_| None;
    for (row, exit, message, held, kept, said, expected) in [
        (
            "init told to stop while its build fails",
            1, "cargo metadata --locked failed: error: x",
            None, Some(true), told,
            "Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved.\ncargo metadata --locked failed: error: x",
        ),
        (
            "init told to stop with a held-open line",
            1, "cargo metadata --locked failed: error: x",
            Some("a pipe was held open"), Some(true), told,
            "a pipe was held open\nJin was told to stop; it ended 1 run and launched nothing more. What finished is saved.\ncargo metadata --locked failed: error: x",
        ),
        (
            "init told to stop with results lost",
            1, "cargo metadata --locked failed: error: x",
            None, Some(false), told,
            "Jin was told to stop; it ended 1 run and launched nothing more. What finished is not kept.\ncargo metadata --locked failed: error: x",
        ),
        (
            "init not told to stop",
            1, "cargo metadata --locked failed: error: x",
            None, None, silent,
            "cargo metadata --locked failed: error: x",
        ),
        (
            "one ended, nothing finished",
            1, "cargo metadata --locked failed: error: x",
            None, None, told,
            "Jin was told to stop; it ended 1 run and launched nothing more.\ncargo metadata --locked failed: error: x",
        ),
        (
            "exit 5 told to stop",
            5, "not finished", None, Some(true), told,
            "not finished\nJin was told to stop; it ended 1 run and launched nothing more. What finished is saved. Repeat the same command.",
        ),
    ] {
        assert_eq!(
            super::told_ending::told_ending(exit, message, held.map(str::to_owned), 1, kept, said),
            expected,
            "{row}",
        );
    }
}
