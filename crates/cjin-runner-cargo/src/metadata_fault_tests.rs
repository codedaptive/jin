use super::metadata_fault::metadata_fault;

#[test]
fn metadata_fault_shapes_only_an_unshaped_failure() {
    let command = "cargo metadata --no-deps";
    let slower = "tool fault: tool-failed; slower path: cargo metadata --no-deps run by hand until it answers, then the same command";
    let bound = cjin_runner::stopped_text("cargo metadata", std::time::Duration::from_secs(5), true, "listing-timeout");
    let stop = cjin_runner::told_to_stop("cargo metadata");
    let started = "4:cargo: cargo metadata --no-deps: not installed\ntool fault: tool-missing; slower path: cargo installed, then the same command";
    for (case, result, expected) in [
        ("exit", Err("cargo metadata --no-deps exited with exit status: 3:\nnoise\nerror: broken\n".to_string()),
            format!("4:cargo: cargo metadata --no-deps: exited with 3: error: broken\n{slower}")),
        ("exit code", Err("cargo metadata --no-deps exited with exit code: 3:\nnoise\nerror: broken\n".to_string()),
            format!("4:cargo: cargo metadata --no-deps: exited with 3: error: broken\n{slower}")),
        ("start fault", Err(started.to_string()), started.to_string()),
        ("bound", Err(bound.clone()), bound.clone()),
        ("stop", Err(stop.clone()), stop.clone()),
    ] {
        assert_eq!(metadata_fault(command, result).unwrap_err(), expected, "{case}");
    }
    assert_eq!(metadata_fault(command, Ok("{\"a\":1}".into())).unwrap(), serde_json::json!({"a": 1}));
}
