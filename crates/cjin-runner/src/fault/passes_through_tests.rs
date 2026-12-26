// codechi:test zut
#[test]
fn passes_through() {
    for (error, expected) in [
        ("git rev-list HEAD was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.", false),
        ("git rev-list HEAD was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.", false),
        ("4:git rev-list HEAD: no answer within 60 s; it was stopped with every process it started; tool fault: git; slower path: the same command once git answers", true),
        ("1:the build failed: error[E0308]", true),
        ("git rev-list --max-parents=0 HEAD: fatal: ambiguous argument 'HEAD'", false),
        ("cargo metadata exited with 3:\nerror: broken", false),
    ] {
        assert_eq!(crate::passes_through(error), expected, "{error}");
    }
}
