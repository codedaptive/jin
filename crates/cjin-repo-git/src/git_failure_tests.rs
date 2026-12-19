// codechi:test zut
mod git_failure {
    use crate::git_failure::git_failure;

    #[test]
    fn only_a_signal_during_a_stop_overrides_the_fault() {
        for (signal, stopped, expected) in [
            (false, false, "git ls-tree: failed"),
            (false, true, "git ls-tree: failed"),
            (true, false, "git ls-tree: failed"),
            (true, true, "git ls-tree was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."),
        ] {
            assert_eq!(
                git_failure("git ls-tree", signal, stopped, "git ls-tree: failed".into()),
                expected,
                "signal={signal}, stopped={stopped}"
            );
        }
    }
}
