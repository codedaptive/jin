use super::metadata_fault::metadata_fault;
use cjin_runner::{RunFault::{Failed, Stopped}, StopKind::{Bound, Ended, Refused}};

#[test]
fn metadata_fault_tells_a_failed_listing_from_a_tool_fault() {
    let command = "cargo metadata --no-deps";
    let bound = cjin_runner::stopped_text("cargo metadata", std::time::Duration::from_secs(5), true, "listing-timeout");
    let stop = cjin_runner::told_to_stop("cargo metadata");
    let refused = cjin_runner::refused_by_stop("cargo metadata");
    let seen = std::time::Instant::now();
    let top = std::path::Path::new("/work");
    for (reason, slower, cause) in [
        ("tool-missing", "cargo installed, then the same command", "cargo: cargo metadata --no-deps: not installed"),
        ("tool-failed", "cargo metadata --no-deps run by hand until it answers, then the same command", "cargo: cargo metadata --no-deps: Permission denied (os error 13)"),
        ("lock-stale", "cargo update", "cargo could not use a/Cargo.lock"),
        ("listing-timeout", "[limits] build = \"1m\" in jin.toml", "cargo metadata was stopped at the 5 s deadline, with every process it started."),
    ] {
        let met = cjin_runner::MetFault { fault: cjin_cases::ToolFault::new(reason, slower), cause: cause.into(), met: seen };
        assert_eq!(metadata_fault(command, Err(met.clone().into()), top, false, seen), Err(met.into()), "{reason}");
    }
    let invalid = metadata_fault(command, Ok("!".into()), top, false, seen);
    let Err(cjin_runner::StepFault::Tool(met)) = invalid else { panic!("{invalid:?}") };
    assert_eq!(met.cause, "cargo: cargo metadata --no-deps: expected value at line 1 column 1");
    assert_eq!(met.fault, cjin_cases::ToolFault::new("internal", "the tests run by their own tool, without Jin"));
    let unlisted = "error: current package believes it's in a workspace when it's not: x";
    for (case, result, expected) in [
        ("started and failed", Err(Failed("cargo metadata --no-deps exited with exit status: 3:\nerror: broken\n\nCaused by:\n  no such key".into())),
            Failed("1:cargo metadata --no-deps failed: error: broken\n\nCaused by:\n  no such key".into())),
        ("ended by a signal", Err(Failed("cargo metadata --no-deps exited with signal: 9 (SIGKILL):\nnoise".into())),
            Failed("1:cargo metadata --no-deps failed: signal: 9 (SIGKILL)\nnoise".into())),
        ("failed and printed nothing", Err(Failed("cargo metadata --no-deps exited with exit status: 3:\n".into())),
            Failed("1:cargo metadata --no-deps failed: exit status: 3".into())),
        ("unlisted member", Err(Failed(unlisted.into())), Failed(format!("1:Cargo refuses to list a package its workspace does not list: {unlisted}"))),
        ("bound", Err(Stopped(Bound, bound.clone())), Stopped(Bound, bound)),
        ("stop", Err(Stopped(Ended, stop.clone())), Stopped(Ended, stop)),
        ("refused", Err(Stopped(Refused, refused.clone())), Stopped(Refused, refused)),
    ] {
        assert_eq!(metadata_fault(command, result.map_err(Into::into), top, false, seen), Err(expected.into()), "{case}");
    }
    assert_eq!(metadata_fault(command, Ok("{\"a\":1}".into()), top, false, seen).unwrap(), serde_json::json!({"a": 1}));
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
        assert_eq!(metadata_fault(command, Err(Failed(error).into()), std::path::Path::new("/work"), false, std::time::Instant::now()), Err(Failed(expected.into()).into()), "{case}");
    }
}
