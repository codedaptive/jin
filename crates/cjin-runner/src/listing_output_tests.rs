#[cfg(unix)]
#[test]
fn listing_output_tags_a_failure_and_leaves_a_stop_untagged() {
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;
    use std::time::Duration;

    let bound_line = format!("y {}", crate::BOUND_STOP);
    for (status, bounded, stopped, stdout, stderr, expected, detail, at_bound) in [
        (Some(ExitStatus::from_raw(0)), false, false, "out", "", Ok("out"), "", false),
        (Some(ExitStatus::from_raw(256)), false, false, "a\nb", "", Err("1:x exited with"), "b", false),
        (Some(ExitStatus::from_raw(9)), false, false, "", "", Err("1:x exited with signal SIGKILL"), "", false),
        (Some(ExitStatus::from_raw(256)), false, false, "", bound_line.as_str(), Err("x exited with"), "y was stopped at the bound", true),
        (None, true, false, "", "", Err("x was stopped at the bound"), "", true),
        (None, false, true, "", "", Err("x was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."), "", false),
        (None, false, false, "", "", Err("4:x was stopped at the 5 s deadline"), "", false),
    ] {
        let ended = crate::Ended {
            status,
            stdout: stdout.to_owned(),
            stderr: stderr.to_owned(),
            limit: Duration::from_secs(5),
            bounded,
            cut: false,
            held: false,
            stop: stopped.then_some(crate::StopKind::Ended),
            fault: None,
        };
        let result = ended.listing_output("x", "build-timeout");
        match expected {
            Ok(text) => assert_eq!(result.as_deref(), Ok(text)),
            Err(prefix) => {
                let error = result.unwrap_err();
                assert!(error.starts_with(prefix), "{error}");
                assert!(error.contains(detail), "{error}");
                assert_eq!(crate::at_bound(&error), at_bound, "{error}");
            }
        }
    }
}
