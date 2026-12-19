use super::error_exit::error_exit;

#[test]
fn errors_distinguish_ended_runs_from_prior_faults_and_findings() {
    let fault = "x\ntool fault: internal; slower path: the tests run by their own tool, without Jin";
    for (error, stopped, allow, exit, message, ended) in [
        ("x", false, false, 4, fault, false),
        ("x", true, true, 4, fault, false),
        ("4:ended because Jin was told to stop", true, false, 5, "ended because Jin was told to stop", true),
        ("1:x", false, true, 1, "x", false),
        ("1:x", false, false, 4, fault, false),
        ("4:x\ntool fault: git; slower path: retry", false, false, 4, "x\ntool fault: git; slower path: retry", false),
        ("3:x", false, true, 4, fault, false),
    ] {
        assert_eq!(error_exit(error, stopped, allow), (exit, message.to_owned(), ended), "{error} stopped={stopped} allow={allow}");
    }
}
