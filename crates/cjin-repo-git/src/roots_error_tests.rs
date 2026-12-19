#[test]
fn roots_error() {
    for (row, error, expected) in [
        (
            "stop requested",
            "git rev-list HEAD was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.",
            "git rev-list HEAD was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.",
        ),
        (
            "invocation bound",
            "git rev-list HEAD was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.",
            "git rev-list HEAD was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.",
        ),
        (
            "git fault",
            "4:git rev-list HEAD: no answer within 60 s; it was stopped with every process it started; tool fault: git; slower path: the same command once git answers",
            "4:git rev-list HEAD: no answer within 60 s; it was stopped with every process it started; tool fault: git; slower path: the same command once git answers",
        ),
        (
            "missing HEAD",
            "git rev-list --max-parents=0 HEAD: fatal: ambiguous argument 'HEAD'",
            "git rev-list --max-parents=0 HEAD: fatal: ambiguous argument 'HEAD'. Commit once before proving.",
        ),
    ] {
        assert_eq!(crate::roots_error::roots_error(error.into()), expected, "{row}");
    }
}
