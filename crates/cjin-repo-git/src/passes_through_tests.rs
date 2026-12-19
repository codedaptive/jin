// codechi:test zut
#[test]
fn passes_through() {
    for (error, expected) in [
        ("git rev-list HEAD was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.", true),
        ("git rev-list HEAD was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.", true),
        ("4:git rev-list HEAD: no answer within 60 s; it was stopped with every process it started; tool fault: git; slower path: the same command once git answers", true),
        ("git rev-list --max-parents=0 HEAD: fatal: ambiguous argument 'HEAD'", false),
    ] {
        assert_eq!(crate::passes_through::passes_through(error), expected, "{error}");
    }
}
