// codechi:test zut
#[test]
fn file_states_error() {
    let stop = "git ls-tree -r -z --full-tree v1^{tree} was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    let bound = "git ls-tree -r -z --full-tree v1^{tree} was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    let fault = "4:git ls-tree -r -z --full-tree v1^{tree}: no answer within 60 s; it was stopped with every process it started; tool fault: git; slower path: the same command once git answers";
    for (row, error, expected) in [
        ("stop", stop, stop),
        ("bound cut", bound, bound),
        ("git fault", fault, fault),
        (
            "bad revision",
            "git ls-tree -r -z --full-tree v1^{tree}: fatal: Not a valid object name v1^{tree}",
            "v1 is not a revision here (git ls-tree -r -z --full-tree v1^{tree}: fatal: Not a valid object name v1^{tree}).",
        ),
    ] {
        assert_eq!(crate::file_states_error::file_states_error("v1", error.into()), expected, "{row}");
    }
}
