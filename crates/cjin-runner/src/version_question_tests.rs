// codechi:test zut
#[cfg(unix)]
#[test]
fn answers_and_faults() {
    use crate::{MetFault, RunFault::Stopped, StepFault::{Run, Tool}, StopKind::{Bound, Ended, Refused}};
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;
    use std::time::Duration;

    let limit_at = std::time::Instant::now();
    let seen = limit_at + Duration::from_millis(20);
    let start = MetFault::new("cargo", "cargo -V", "not installed", "tool-missing", seen);
    let classified = MetFault::new("other", "other -V", "4:classified", "tool-failed", seen);
    let ended = |status, stop, stdout: &str, stderr: &str| Ok(crate::Ended {
        seen,
        status, stdout: stdout.into(), stderr: stderr.into(), limit: Duration::from_secs(5),
        bounded: false, cut: false, held: false, stop, fault: None,
        limit_met: (status.is_none() && stop.is_none()).then_some(limit_at),
    });
    let met_after_the_bound = Ok(crate::Ended {
        seen, limit_met: None,
        status: Some(ExitStatus::from_raw(256)), stdout: String::new(), stderr: "last".into(),
        limit: Duration::from_secs(5), bounded: false, cut: false, held: false, stop: None,
        fault: Some(crate::MetFault::new("cargo", "cargo -V", "exited with 1", "tool-failed", std::time::Instant::now())),
    });
    let at_bound = Ok(crate::Ended {
        seen, limit_met: None,
        status: None, stdout: String::new(), stderr: String::new(), limit: Duration::from_secs(5),
        bounded: true, cut: false, held: false, stop: None, fault: None,
    });
    for (name, result, label, root, expected) in [
        ("success", ended(Some(ExitStatus::from_raw(0)), None, "first", "second"), "the Cargo build", "a", Ok("firstsecond".to_owned())),
        ("exit", ended(Some(ExitStatus::from_raw(256)), None, "partial", "first\nlast\n  \n"), "the Cargo build", "crates/a",
            Err(Tool(MetFault {
                cause: "cargo: cargo -V: crates/a: exited with 1: last".into(), met: seen,
                fault: cjin_cases::ToolFault::new("tool-failed", "cargo -V run by hand until it answers, then the same command"),
            }))),
        ("start", Err(start.clone()), "the Cargo build", "", Err(Tool(start))),
        ("fault", Err(classified.clone()), "the Cargo build", "a", Err(Tool(classified))),
        ("deadline", ended(None, None, "", ""), "the Cargo build", "a",
            Err(Tool(MetFault {
                cause: "the Cargo build was stopped at the 5 s deadline, with every process it started.".into(), met: limit_at,
                fault: cjin_cases::ToolFault::new("build-timeout", "[limits] build = \"1m\" in jin.toml"),
            }))),
        ("stopped at the bound while it ran", at_bound, "the Cargo build", "a",
            Err(Run(Stopped(Bound, "the Cargo build was stopped at the bound --within gave this invocation, with every process it started. \
                 Give a larger --within, or none.".into())))),
        ("failed after the bound", met_after_the_bound, "the Cargo build", "a",
            Err(Run(Stopped(Bound, "the Cargo build was stopped at the bound --within gave this invocation. Give a larger --within, or none.".into())))),
        ("stopped", ended(None, Some(Refused), "", ""), "the Cargo build", "a",
            Err(Run(Stopped(Refused, "the Cargo build was not started, because Jin was told to stop; it runs again on the next call.".into())))),
        ("stopped while it ran", ended(None, Some(Ended), "cargo 1.0.0", ""), "the Cargo build", "a",
            Err(Run(Stopped(Ended, "the Cargo build was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.".into())))),
        ("stopped metadata", ended(None, Some(Refused), "", ""), "cargo metadata", "a",
            Err(Run(Stopped(Refused, "cargo metadata was not started, because Jin was told to stop; it runs again on the next call.".into())))),
    ] {
        let answer = crate::version_question(result, "cargo", "cargo -V", label, root, "build-timeout");
        assert_eq!(answer, expected, "{name}");
    }
}
