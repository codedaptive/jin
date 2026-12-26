// codechi:test zit

#[cfg(unix)]
#[test]
fn build_returns_output_or_classified_error() {
    for (program, args, expected, detail) in [
        ("sh", &["-c", "echo built"][..], Ok("built\n"), None),
        ("sh", &["-c", "echo nope >&2; exit 1"][..], Err("1:"), Some("nope")),
        ("sh", &["-c", "kill -9 $$"][..], Err("1:"), Some("signal SIGKILL")),
        ("/nonexistent/jin-no-such-build-tool", &[][..], Err("4:"), Some("/nonexistent/jin-no-such-build-tool: /nonexistent/jin-no-such-build-tool: not installed\n\
            tool fault: tool-missing; slower path: /nonexistent/jin-no-such-build-tool installed, then the same command")),
    ] {
        let cmd = procio::Cmd { args: args.iter().map(Into::into).collect(), ..procio::Cmd::new(program) };
        let faults = cjin_runner::BoundFaults::default();
        let result = cjin_runner::run_build(&cmd, "build-timeout", &faults, "root");
        assert_eq!(faults.take("root"), None, "{program} {args:?}");
        match (result, expected) {
            (Ok(output), Ok(expected)) => assert_eq!(output, expected, "{program} {args:?}"),
            (Err(cjin_runner::RunFault::Failed(error)), Err(prefix)) => {
                assert!(error.starts_with(prefix), "{program} {args:?}: {error}");
                if let Some(detail) = detail { assert!(error.contains(detail), "{error}"); }
            }
            (result, expected) => panic!("{program} {args:?}: expected {expected:?}, got {result:?}"),
        }
    }
}
