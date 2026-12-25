mod stopped {
    use crate::stopped::stopped;
    use cjin_runner::told_to_stop;

    const BOUND: &str = "the Cargo build was stopped at the bound --within gave this invocation, with every process it \
        started. Give a larger --within, or none.";

    macro_rules! rows {
        ($($name:ident: $error:expr, $expected:literal;)*) => {
            $(#[test]
            fn $name() { assert_eq!(stopped($error), $expected); })*
        };
    }

    rows! {
        stop: &told_to_stop("p:example"), true;
        bound: BOUND, true;
        test_bound: &cjin_runner::stopped_at_bound("py:a/test_a.py::test_a", std::time::Duration::from_secs(1)), true;
        ting_wait: "the --within bound passed while Jin waited for Ting to be ready for /tmp/repo; the wait was stopped.", true;
        fault: "4:git failed", false;
        build: "1:restart", false;
    }
}
