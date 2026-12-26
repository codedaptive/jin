#[cfg(unix)]
#[test]
fn output_reports_exit_or_stop() {
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;
    use std::time::Duration;

    let cases = [
        (Some(ExitStatus::from_raw(0)), false, false, false, "out", Ok("out")),
        (Some(ExitStatus::from_raw(256)), false, false, false, "a\nb", Err("exit")),
        (None, true, false, false, "", Err("bound")),
        (None, true, true, false, "a\nb", Err("x was stopped at the bound --within gave this invocation. Give a larger --within, or none.")),
        (None, false, false, true, "", Err("told")),
        (None, true, false, true, "", Err("told")),
        (None, false, false, false, "", Err("limit")),
    ];
    for (status, bounded, cut, stopped, stdout, expected) in cases {
        let ended = crate::Ended {
            status,
            stdout: stdout.to_owned(),
            stderr: String::new(),
            limit: Duration::from_secs(5),
            bounded,
            cut,
            held: false, stop: stopped.then_some(crate::StopKind::Ended), fault: None,
        };
        let result = ended.output("x", "build-timeout");
        match expected {
            Ok(text) => assert_eq!(result.as_deref(), Ok(text)),
            Err("exit") => {
                let error = result.unwrap_err();
                assert!(error.starts_with("x exited with"), "{error}");
                assert!(error.contains('b'), "{error}");
            }
            Err("told") => assert_eq!(result.unwrap_err(), crate::told_to_stop("x")),
            Err("bound") => {
                let error = result.unwrap_err();
                assert!(error.starts_with("x was stopped at the bound"), "{error}");
            }
            Err("limit") => {
                assert_eq!(result.unwrap_err(), "4:x was stopped at the 5 s deadline, with every process it started.\ntool fault: build-timeout; slower path: [limits] build = \"1m\" in jin.toml")
            }
            Err(text) => assert_eq!(result, Err(text.to_owned())),
        }
    }
}

#[test]
fn output_distinguishes_a_refusal_from_a_stopped_wait() {
    use std::time::Duration;

    let refused = crate::Ended::too_late(Duration::from_secs(5), false, true).unwrap()
        .output("x", "build-timeout");
    assert_eq!(refused, Err(crate::refused_by_stop("x")));

    let stopped = crate::Ended::from_drained(
        "x",
        crate::WaitEnd::Stopped,
        crate::Drained { stdout: vec![], stderr: vec![], held: false, holders: vec![] },
        Duration::from_secs(5),
        false,
        false,
        None,
    ).output("x", "build-timeout");
    assert_eq!(stopped, Err(crate::told_to_stop("x")));

    assert_eq!(crate::Ended::too_late(Duration::ZERO, true, false).unwrap().stop, None);
}

#[test]
fn from_drained_keeps_the_fault_it_is_given() {
    use std::time::{Duration, Instant};

    let met = crate::MetFault::new("x", "x -V", "boom", "tool-failed", Instant::now());
    for (name, fault) in [("a fault", Some(met)), ("no fault", None)] {
        let ended = crate::Ended::from_drained(
            "x",
            crate::WaitEnd::Deadline,
            crate::Drained { stdout: vec![], stderr: vec![], held: false, holders: vec![] },
            Duration::from_secs(5),
            true,
            true,
            fault.clone(),
        );
        assert_eq!(ended.fault, fault, "{name}");
    }
}
