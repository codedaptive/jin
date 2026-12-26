#[cfg(unix)]
#[test]
fn build_output_classifies_the_process_outcome() {
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;
    use std::time::Duration;

    for (status, bounded, stopped, stdout, expected, detail) in [
        (Some(ExitStatus::from_raw(0)), false, false, "out", Ok("out"), None),
        (Some(ExitStatus::from_raw(256)), false, false, "a\nb", Err("1:x exited with"), Some("b")),
        (Some(ExitStatus::from_raw(9)), false, false, "", Err("1:x exited with signal SIGKILL"), None),
        (None, true, false, "", Err("x was stopped at the bound"), None),
        (None, false, true, "", Err("x was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."), None),
        (None, false, false, "", Err("4:x was stopped at the 5 s deadline, with every process it started."), None),
    ] {
        let ended = crate::Ended {
            status,
            stdout: stdout.to_owned(),
            stderr: String::new(),
            limit: Duration::from_secs(5),
            bounded,
            cut: false,
            held: false,
            stop: stopped.then_some(crate::StopKind::Ended),
            fault: None,
        };
        let result = ended.build_output("x", "build-timeout");
        match expected {
            Ok(text) => assert_eq!(result.as_deref(), Ok(text)),
            Err(prefix) => {
                let error = result.unwrap_err();
                assert!(error.starts_with(prefix), "{error}");
                if let Some(detail) = detail { assert!(error.contains(detail), "{error}"); }
                if stopped { assert_eq!(error, prefix); }
            }
        }
    }
}
