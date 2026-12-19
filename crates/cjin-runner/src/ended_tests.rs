#[cfg(unix)]
#[test]
fn output_reports_exit_or_stop() {
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;
    use std::time::Duration;

    let cases = [
        (Some(ExitStatus::from_raw(0)), false, false, "out", Ok("out")),
        (Some(ExitStatus::from_raw(256)), false, false, "a\nb", Err("exit")),
        (None, true, false, "", Err("bound")),
        (None, false, false, "", Err("limit")),
        (None, false, true, "", Err("told")),
        (None, true, true, "", Err("told")),
    ];
    for (status, bounded, stopped, stdout, expected) in cases {
        let ended = crate::Ended {
            status,
            stdout: stdout.to_owned(),
            stderr: String::new(),
            limit: Duration::from_secs(5),
            bounded,
            held: false, stopped,
        };
        let result = ended.output("x", "build-timeout");
        match expected {
            Ok(text) => assert_eq!(result.as_deref(), Ok(text)),
            Err("exit") => {
                let error = result.unwrap_err();
                assert!(error.starts_with("x exited with"), "{error}");
                assert!(error.contains('b'), "{error}");
            }
            Err("bound") => {
                let error = result.unwrap_err();
                assert!(error.starts_with("x was stopped at the bound"), "{error}");
            }
            Err("limit") => {
                assert_eq!(result.unwrap_err(), "4:x was stopped at the 5 s deadline, with every process it started.\ntool fault: build-timeout; slower path: [limits] build = \"1m\" in jin.toml")
            }
            Err("told") => {
                assert_eq!(result.unwrap_err(), "x was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.")
            }
            _ => unreachable!(),
        }
    }
}
