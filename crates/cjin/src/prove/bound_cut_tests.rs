use crate::prove::bound_cut::bound_cut;

#[test]
fn cut_at_deadline() {
    let stop = cjin_runner::told_to_stop("git rev-parse");
    let git = "4:git rev-parse: failed\ntool fault: git; slower path: the same command once git answers";
    for (error, past, launched, expected) in [
        (git, true, false, Err("4:git rev-parse: failed\ntool fault: git; slower path: the same command once git answers\ntool fault: no-progress; slower path: a longer --within, or none")),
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
