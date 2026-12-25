use super::metadata_fault::metadata_fault;

#[test]
fn metadata_fault_tells_a_failed_listing_from_a_tool_fault() {
    let command = "cargo metadata --no-deps";
    let bound = cjin_runner::stopped_text("cargo metadata", std::time::Duration::from_secs(5), true, "listing-timeout");
    let timeout = cjin_runner::stopped_text("cargo metadata", std::time::Duration::from_secs(5), false, "listing-timeout");
    let stop = cjin_runner::told_to_stop("cargo metadata");
    let missing = "4:cargo: cargo metadata --no-deps: not installed\ntool fault: tool-missing; slower path: cargo installed, then the same command";
    let unstartable = "4:cargo: cargo metadata --no-deps: Permission denied (os error 13)\ntool fault: tool-failed; slower path: cargo metadata --no-deps run by hand until it answers, then the same command";
    let stale = "4:cargo could not use a/Cargo.lock\ntool fault: lock-stale; slower path: cargo update";
    let unlisted = "1:Cargo refuses to list a package its workspace does not list: error: x";
    for (case, result, expected) in [
        ("started and failed", Err("cargo metadata --no-deps exited with exit status: 3:\nerror: broken\n\nCaused by:\n  no such key".to_string()),
            "1:cargo metadata --no-deps failed: error: broken\n\nCaused by:\n  no such key"),
        ("ended by a signal", Err("cargo metadata --no-deps exited with signal: 9 (SIGKILL):\nnoise".to_string()),
            "1:cargo metadata --no-deps failed: signal: 9 (SIGKILL)\nnoise"),
        ("failed and printed nothing", Err("cargo metadata --no-deps exited with exit status: 3:\n".to_string()),
            "1:cargo metadata --no-deps failed: exit status: 3"),
        ("not JSON", Ok("!".to_string()),
            "4:cargo: cargo metadata --no-deps: expected value at line 1 column 1\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
        ("missing", Err(missing.to_string()), missing),
        ("could not start", Err(unstartable.to_string()), unstartable),
        ("lock stale", Err(stale.to_string()), stale),
        ("unlisted member", Err(unlisted.to_string()), unlisted),
        ("timeout", Err(timeout.clone()), &timeout),
        ("bound", Err(bound.clone()), &bound),
        ("stop", Err(stop.clone()), &stop),
    ] {
        assert_eq!(metadata_fault(command, result).unwrap_err(), expected, "{case}");
    }
    assert_eq!(metadata_fault(command, Ok("{\"a\":1}".into())).unwrap(), serde_json::json!({"a": 1}));
}
