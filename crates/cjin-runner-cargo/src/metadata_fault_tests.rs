use super::metadata_fault::metadata_fault;
use cjin_runner::{RunFault::{Failed, Stopped}, StopKind::{Bound, Ended, Refused}};

#[test]
fn metadata_fault_tells_a_failed_listing_from_a_tool_fault() {
    let command = "cargo metadata --no-deps";
    let bound = cjin_runner::stopped_text("cargo metadata", std::time::Duration::from_secs(5), true, "listing-timeout");
    let timeout = cjin_runner::stopped_text("cargo metadata", std::time::Duration::from_secs(5), false, "listing-timeout");
    let stop = cjin_runner::told_to_stop("cargo metadata");
    let refused = cjin_runner::refused_by_stop("cargo metadata");
    let missing = "4:cargo: cargo metadata --no-deps: not installed\ntool fault: tool-missing; slower path: cargo installed, then the same command";
    let unstartable = "4:cargo: cargo metadata --no-deps: Permission denied (os error 13)\ntool fault: tool-failed; slower path: cargo metadata --no-deps run by hand until it answers, then the same command";
    let stale = "4:cargo could not use a/Cargo.lock\ntool fault: lock-stale; slower path: cargo update";
    let unlisted = "1:Cargo refuses to list a package its workspace does not list: error: x";
    for (case, result, expected) in [
        ("started and failed", Err(Failed("cargo metadata --no-deps exited with exit status: 3:\nerror: broken\n\nCaused by:\n  no such key".into())),
            Failed("1:cargo metadata --no-deps failed: error: broken\n\nCaused by:\n  no such key".into())),
        ("ended by a signal", Err(Failed("cargo metadata --no-deps exited with signal: 9 (SIGKILL):\nnoise".into())),
            Failed("1:cargo metadata --no-deps failed: signal: 9 (SIGKILL)\nnoise".into())),
        ("failed and printed nothing", Err(Failed("cargo metadata --no-deps exited with exit status: 3:\n".into())),
            Failed("1:cargo metadata --no-deps failed: exit status: 3".into())),
        ("not JSON", Ok("!".to_string()),
            Failed("4:cargo: cargo metadata --no-deps: expected value at line 1 column 1\ntool fault: internal; slower path: the tests run by their own tool, without Jin".into())),
        ("missing", Err(Failed(missing.into())), Failed(missing.into())),
        ("could not start", Err(Failed(unstartable.into())), Failed(unstartable.into())),
        ("lock stale", Err(Failed(stale.into())), Failed(stale.into())),
        ("unlisted member", Err(Failed(unlisted.into())), Failed(unlisted.into())),
        ("timeout", Err(Failed(timeout.clone())), Failed(timeout)),
        ("bound", Err(Stopped(Bound, bound.clone())), Stopped(Bound, bound)),
        ("stop", Err(Stopped(Ended, stop.clone())), Stopped(Ended, stop)),
        ("refused", Err(Stopped(Refused, refused.clone())), Stopped(Refused, refused)),
    ] {
        assert_eq!(metadata_fault(command, result), Err(expected), "{case}");
    }
    assert_eq!(metadata_fault(command, Ok("{\"a\":1}".into())).unwrap(), serde_json::json!({"a": 1}));
}

#[test]
fn metadata_fault_keeps_a_child_stop_phrase_a_fault() {
    let command = "cargo metadata --no-deps";
    for (case, error, expected) in [
        (
            "told",
            format!(
                "cargo metadata --no-deps exited with exit status: 101:\nerror: {}",
                cjin_runner::told_to_stop("x")
            ),
            "1:cargo metadata --no-deps failed: error: x was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.",
        ),
        (
            "bound",
            "cargo metadata --no-deps exited with exit status: 101:\nerror: x was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.".to_string(),
            "1:cargo metadata --no-deps failed: error: x was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.",
        ),
    ] {
        assert_eq!(metadata_fault(command, Err(Failed(error))), Err(Failed(expected.into())), "{case}");
    }
}
