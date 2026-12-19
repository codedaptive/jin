#[cfg(unix)]
#[test]
fn output_reports_exit_or_stop() {
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;
    use std::time::Duration;

    let cases = [
        (Some(ExitStatus::from_raw(0)), false, "out", Ok("out")),
        (Some(ExitStatus::from_raw(256)), false, "a\nb", Err("exit")),
        (None, true, "", Err("bound")),
        (None, false, "", Err("limit")),
    ];
    for (status, bounded, stdout, expected) in cases {
        let ended = crate::Ended {
            status,
            stdout: stdout.to_owned(),
            stderr: String::new(),
            limit: Duration::from_secs(5),
            bounded,
            held: false,
            stopped: false,
        };
        let result = ended.output("x");
        match expected {
            Ok(text) => assert_eq!(result.as_deref(), Ok(text)),
            Err("exit") => {
                let error = result.unwrap_err();
                assert!(error.starts_with("x exited with"), "{error}");
                assert!(error.contains('b'), "{error}");
            }
            Err("bound") => assert!(result.unwrap_err().starts_with("4:")),
            Err("limit") => assert_eq!(result.unwrap_err(), "x was stopped after 5 s"),
            _ => unreachable!(),
        }
    }
}
