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
        (None, false, true, "", Err("told")),
        (None, true, true, "", Err("told")),
        (None, false, false, "", Err("limit")),
    ];
    for (status, bounded, stopped, stdout, expected) in cases {
        let ended = crate::Ended {
            status,
            stdout: stdout.to_owned(),
            stderr: String::new(),
            limit: Duration::from_secs(5),
            bounded,
            held: false, stop: stopped.then_some(crate::StopKind::Ended),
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
            _ => unreachable!(),
        }
    }
}

#[test]
fn output_distinguishes_a_refusal_from_a_stopped_wait() {
    use crate::{Drained, Ended, WaitEnd};
    use std::time::Duration;

    let limit = Duration::from_secs(5);
    let refused = Ended::too_late(limit, false, true).unwrap();
    assert_eq!(refused.output("x", "build-timeout"), Err(crate::refused_by_stop("x")));
    let drained = Drained { stdout: vec![], stderr: vec![], held: false, holders: vec![] };
    let ended = Ended::from_drained("x", WaitEnd::Stopped, drained, limit, false);
    assert_eq!(ended.output("x", "build-timeout"), Err(crate::told_to_stop("x")));
    assert_eq!(Ended::too_late(Duration::ZERO, true, false).unwrap().stop, None);
}
