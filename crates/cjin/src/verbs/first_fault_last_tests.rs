// codechi:test zut
use super::first_fault_last::first_fault_last;

#[test]
fn first_fault_is_the_last_block() {
    let listing = "cargo:crates/a: cargo test --list passed its deadline\ntool fault: listing-timeout; slower path: A longer `[limits] build`";
    let two_listings = "cargo:crates/a: cargo test --list passed its deadline\ntool fault: listing-timeout; slower path: A longer `[limits] build`\ncargo:crates/b: cargo test --list passed its deadline\ntool fault: listing-timeout; slower path: A longer `[limits] build`";
    let ting = "Ting not ready, nothing run: Ting's index is stale: 2 files\ntool fault: ting-not-ready; slower path: The same command once Ting is ready";
    let git = "git rev-parse failed\ntool fault: git; slower path: The same command once git answers";
    let stop = "cjin was told to stop: it ended 0 runs and launched nothing more; what finished is saved.";
    for (row, earlier, stopped, message, expected) in [
        ("listing then Ting", Some(listing), None, ting, vec![
            "Ting not ready, nothing run: Ting's index is stale: 2 files",
            "tool fault: ting-not-ready; slower path: The same command once Ting is ready",
            "cargo:crates/a: cargo test --list passed its deadline",
            "tool fault: listing-timeout; slower path: A longer `[limits] build`",
        ]),
        ("listing then git", Some(listing), None, git, vec![
            "git rev-parse failed",
            "tool fault: git; slower path: The same command once git answers",
            "cargo:crates/a: cargo test --list passed its deadline",
            "tool fault: listing-timeout; slower path: A longer `[limits] build`",
        ]),
        ("two listings then Ting", Some(two_listings), None, ting, vec![
            "cargo:crates/b: cargo test --list passed its deadline",
            "tool fault: listing-timeout; slower path: A longer `[limits] build`",
            "Ting not ready, nothing run: Ting's index is stale: 2 files",
            "tool fault: ting-not-ready; slower path: The same command once Ting is ready",
            "cargo:crates/a: cargo test --list passed its deadline",
            "tool fault: listing-timeout; slower path: A longer `[limits] build`",
        ]),
        ("no earlier", None, None, git, vec![
            "git rev-parse failed",
            "tool fault: git; slower path: The same command once git answers",
        ]),
        ("earlier with no fault line", Some("refused"), None, git, vec![
            "refused",
            "git rev-parse failed",
            "tool fault: git; slower path: The same command once git answers",
        ]),
        ("stop requested", Some(listing), Some(stop), ting, vec![
            "Ting not ready, nothing run: Ting's index is stale: 2 files",
            "tool fault: ting-not-ready; slower path: The same command once Ting is ready",
            "cjin was told to stop: it ended 0 runs and launched nothing more; what finished is saved.",
            "cargo:crates/a: cargo test --list passed its deadline",
            "tool fault: listing-timeout; slower path: A longer `[limits] build`",
        ]),
    ] {
        let result = first_fault_last(earlier.map(str::to_owned), stopped.map(str::to_owned), message.to_owned());
        assert_eq!(result.lines().collect::<Vec<_>>(), expected, "{row}");
    }
}
