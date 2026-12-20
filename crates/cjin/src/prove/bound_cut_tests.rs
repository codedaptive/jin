use crate::prove::bound_cut::bound_cut;

#[test]
fn exit_ranking_cut_at_deadline() {
    let stop = cjin_runner::told_to_stop("git rev-parse");
    let bound = cjin_runner::stopped_text("cargo metadata", std::time::Duration::ZERO, true, "build");
    let git = "4:git rev-parse: failed\ntool fault: git; slower path: the same command once git answers";
    let no_progress = format!("4:the bound passed before the first test could be launched; 0 test runs started. {bound}\ntool fault: no-progress; slower path: a longer --within, or none");
    for (error, past, launched, expected) in [
        (git, true, false, Err("4:the bound passed before the first test could be launched; 0 test runs started. git rev-parse: failed\ntool fault: git; slower path: the same command once git answers\ntool fault: no-progress; slower path: a longer --within, or none")),
        ("4:the bound passed before the first test could be launched; 0 test runs started. ccting status was stopped at the bound --within gave this invocation", true, false, Err("4:the bound passed before the first test could be launched; 0 test runs started. ccting status was stopped at the bound --within gave this invocation\ntool fault: no-progress; slower path: a longer --within, or none")),
        (git, false, true, Err(git)),
        (stop.as_str(), true, true, Err("git rev-parse was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.")),
        (git, true, true, Err(git)),
        ("1:Cargo build failed: error[E0308]", true, true, Err("1:Cargo build failed: error[E0308]")),
        ("1:Cargo build failed: error[E0308]", true, false, Err("1:Cargo build failed: error[E0308]")),
        (bound.as_str(), true, true, Ok(bound.as_str())),
        (bound.as_str(), true, false, Err(no_progress.as_str())),
    ] {
        let result = bound_cut(error.into(), past, launched);
        assert_eq!(result.as_deref().map_err(String::as_str), expected, "{error} past={past} launched={launched}");
    }
}
