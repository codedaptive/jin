use crate::fault_tag::fault_tag;

#[test]
fn fault_tag_preserves_classified_errors() {
    let stopped = cjin_runner::told_to_stop("git rev-parse");
    let bound = "git was stopped at the bound --within gave this invocation";
    for (error, expected) in [
        ("1:Cargo build failed", "1:Cargo build failed"),
        ("4:x\ntool fault: git; slower path: y", "4:x\ntool fault: git; slower path: y"),
        (stopped.as_str(), stopped.as_str()),
        (bound, bound),
        ("listing broke", "4:listing broke"),
    ] {
        assert_eq!(fault_tag(error.into()), expected, "{error}");
    }
}
