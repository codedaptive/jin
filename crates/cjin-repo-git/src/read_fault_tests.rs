// codechi:test zut
#[test]
fn read_fault() {
    for (error, expected) in [
        ("bad path", "ignored files: bad path"),
        ("4:git missing", "4:git missing"),
        ("1:failed", "1:failed"),
        ("git ended because Jin was told to stop", "git ended because Jin was told to stop"),
        ("git was stopped at the bound --within gave this invocation",
         "git was stopped at the bound --within gave this invocation"),
    ] {
        assert_eq!(crate::read_fault("ignored files", error.into()), expected, "{error}");
    }
}
