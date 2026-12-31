// codechi:test zit
use std::process::Command;

#[cfg(unix)]
#[test]
fn build_returns_output_or_classified_error() {
    for (program, args, expected, detail) in [
        ("sh", &["-c", "echo built"][..], Ok("built\n"), None),
        ("sh", &["-c", "echo nope >&2; exit 1"][..], Err("1:"), Some("nope")),
        ("sh", &["-c", "kill -9 $$"][..], Err("4:"), None),
        ("/nonexistent/jin-no-such-build-tool", &[][..], Err("4:"), None),
    ] {
        let result = cjin_runner::run_build(Command::new(program).args(args), "build-timeout", None);
        match (result, expected) {
            (Ok(output), Ok(expected)) => assert_eq!(output, expected, "{program} {args:?}"),
            (Err(error), Err(prefix)) => {
                assert!(error.starts_with(prefix), "{program} {args:?}: {error}");
                if let Some(detail) = detail { assert!(error.contains(detail), "{error}"); }
            }
            (result, expected) => panic!("{program} {args:?}: expected {expected:?}, got {result:?}"),
        }
    }
}
