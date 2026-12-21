use crate::prove::bound_cut::bound_cut;

#[test]
fn cut_at_deadline() {
    let stop = cjin_runner::told_to_stop("git rev-parse");
    let git = "4:git rev-parse: failed\ntool fault: git; slower path: the same command once git answers";
    let store = "4:store not ready, results not kept: the store is locked\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, ccjin prune first";
    for (error, past, launched, expected) in [
        (store, true, true, Err(store)),
        (store, false, true, Err(store)),
        (git, true, false, Err("4:the bound passed before the first test could be launched; 0 test runs started. git rev-parse: failed\ntool fault: no-progress; slower path: a longer --within, or none\ntool fault: git; slower path: the same command once git answers")),
        ("cargo metadata was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.", true, false, Err("4:the bound passed before the first test could be launched; 0 test runs started. cargo metadata was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.\ntool fault: no-progress; slower path: a longer --within, or none")),
        ("4:the bound passed before the first test could be launched; 0 test runs started. ccting status was stopped at the bound --within gave this invocation", true, false, Err("4:the bound passed before the first test could be launched; 0 test runs started. ccting status was stopped at the bound --within gave this invocation\ntool fault: no-progress; slower path: a longer --within, or none")),
        (git, false, true, Err(git)),
        (stop.as_str(), true, true, Err("git rev-parse was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.")),
        (git, true, true, Ok("git rev-parse: failed\ntool fault: git; slower path: the same command once git answers")),
        ("1:Cargo build failed: error[E0308]", true, true, Err("1:Cargo build failed: error[E0308]")),
        ("1:Cargo build failed: error[E0308]", true, false, Err("1:Cargo build failed: error[E0308]")),
    ] {
        let result = bound_cut(error.into(), past, launched);
        assert_eq!(result.as_deref().map_err(String::as_str), expected, "{error} past={past} launched={launched}");
    }
}
