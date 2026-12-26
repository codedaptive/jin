// codechi:test zut
#[cfg(unix)]
#[test]
fn answers_and_faults() {
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;
    use std::time::Duration;

    let ended = |status, stop, stdout: &str, stderr: &str| Ok(crate::Ended {
        status, stdout: stdout.into(), stderr: stderr.into(), limit: Duration::from_secs(5),
        bounded: false, cut: false, held: false, stop, fault: None,
    });
    let met_after_the_bound = Ok(crate::Ended {
        status: Some(ExitStatus::from_raw(256)), stdout: String::new(), stderr: "last".into(),
        limit: Duration::from_secs(5), bounded: false, cut: false, held: false, stop: None,
        fault: Some(crate::MetFault::new("cargo", "cargo -V", "exited with 1", "tool-failed", std::time::Instant::now())),
    });
    let at_bound = Ok(crate::Ended {
        status: None, stdout: String::new(), stderr: String::new(), limit: Duration::from_secs(5),
        bounded: true, cut: false, held: false, stop: None, fault: None,
    });
    for (name, result, label, root, expected) in [
        ("success", ended(Some(ExitStatus::from_raw(0)), None, "first", "second"), "the Cargo build", "a", Ok("firstsecond")),
        ("exit", ended(Some(ExitStatus::from_raw(256)), None, "partial", "first\nlast\n  \n"), "the Cargo build", "crates/a",
            Err("4:cargo: cargo -V: crates/a: exited with 1: last\n\
                 tool fault: tool-failed; slower path: cargo -V run by hand until it answers, then the same command")),
        ("start", Err("not found".into()), "the Cargo build", "",
            Err("4:cargo: cargo -V: the top: not found\n\
                 tool fault: tool-failed; slower path: cargo -V run by hand until it answers, then the same command")),
        ("fault", Err("4:classified".into()), "the Cargo build", "a", Err("4:classified")),
        ("deadline", ended(None, None, "", ""), "the Cargo build", "a",
            Err("4:the Cargo build was stopped at the 5 s deadline, with every process it started.\n\
                 tool fault: build-timeout; slower path: [limits] build = \"1m\" in jin.toml")),
        ("stopped at the bound while it ran", at_bound, "the Cargo build", "a",
            Err("the Cargo build was stopped at the bound --within gave this invocation, with every process it started. \
                 Give a larger --within, or none.")),
        ("failed after the bound", met_after_the_bound, "the Cargo build", "a",
            Err("the Cargo build was stopped at the bound --within gave this invocation. Give a larger --within, or none.")),
        ("stopped", ended(None, Some(crate::StopKind::Refused), "", ""), "the Cargo build", "a",
            Err("the Cargo build was not started, because Jin was told to stop; it runs again on the next call.")),
        ("stopped while it ran", ended(None, Some(crate::StopKind::Ended), "cargo 1.0.0", ""), "the Cargo build", "a",
            Err("the Cargo build was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.")),
        ("stopped metadata", ended(None, Some(crate::StopKind::Refused), "", ""), "cargo metadata", "a",
            Err("cargo metadata was not started, because Jin was told to stop; it runs again on the next call.")),
    ] {
        let answer = crate::version_question(result, "cargo", "cargo -V", label, root, "build-timeout");
        assert_eq!(answer.as_deref().map_err(String::as_str), expected, "{name}");
    }
}
