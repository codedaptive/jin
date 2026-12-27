// codechi:test zit

#[cfg(unix)]
#[test]
fn build_returns_output_or_classified_error() {
    let mut failed = Vec::new();
    for (program, args, expected, detail) in [
        ("sh", &["-c", "echo built"][..], Ok("built\n"), None),
        ("sh", &["-c", "echo nope >&2; exit 1"][..], Err("1:"), Some("nope")),
        ("sh", &["-c", "kill -9 $$"][..], Err("1:"), Some("signal SIGKILL")),
        ("/nonexistent/jin-no-such-build-tool", &[][..], Err("tool-missing"), None),
    ] {
        let row = std::panic::catch_unwind(|| {
        let cmd = procio::Cmd { args: args.iter().map(Into::into).collect(), ..procio::Cmd::new(program) };
        let faults = cjin_runner::BoundFaults::default();
        let before = std::time::Instant::now();
        let result = cjin_runner::run_build(&cmd, "build-timeout", &faults, "root");
        let after = std::time::Instant::now();
        assert_eq!(faults.take("root"), None, "{program} {args:?}");
        match (result, expected) {
            (Ok(output), Ok(expected)) => assert_eq!(output, expected, "{program} {args:?}"),
            (Err(cjin_runner::StepFault::Run(cjin_runner::RunFault::Failed(error))), Err("1:")) => {
                assert!(error.starts_with("1:"), "{program} {args:?}: {error}");
                if let Some(detail) = detail { assert!(error.contains(detail), "{error}"); }
            }
            (Err(cjin_runner::StepFault::Tool(met)), Err("tool-missing")) => {
                assert_eq!(met.fault.reason, "tool-missing");
                assert_eq!(met.fault.slower_path, "/nonexistent/jin-no-such-build-tool installed, then the same command");
                assert_eq!(met.cause, "/nonexistent/jin-no-such-build-tool: /nonexistent/jin-no-such-build-tool: not installed");
                assert!(before <= met.met && met.met <= after);
            }
            (result, expected) => panic!("{program} {args:?}: expected {expected:?}, got {result:?}"),
        }
        });
        if row.is_err() { failed.push((program, args)); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
