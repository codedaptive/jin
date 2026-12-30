use crate::{RunFault::Stopped, StopKind::Ended};
#[cfg(unix)]
use crate::{RunFault::Failed, StopKind::Bound};

#[cfg(unix)]
#[test]
fn output_reports_exit_or_stop() {
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;
    use std::time::Duration;

    let limit = Duration::from_secs(5);
    let bound = crate::stopped_text("x", limit, true, "build-timeout");
    let seen = std::time::Instant::now();
    let failure = ExitStatus::from_raw(256);
    for (status, bounded, cut, stopped, stdout, expected) in [
        (Some(ExitStatus::from_raw(0)), false, false, false, "out", Ok("out".into())),
        (Some(failure), false, false, false, "a\nb", Err(crate::StepFault::Run(Failed(format!("x exited with {failure}:\na\nb"))))),
        (Some(failure), true, false, false, &bound, Err(crate::StepFault::Run(Failed(format!("x exited with {failure}:\n{bound}"))))),
        (None, true, false, false, "", Err(crate::StepFault::Run(Stopped(Bound, bound.clone())))),
        (None, true, true, false, "a\nb", Err(crate::StepFault::Run(Stopped(Bound, "x was stopped at the bound --within gave this invocation. Give a larger --within, or none.".into())))),
        (None, false, false, true, "", Err(crate::StepFault::Run(Stopped(Ended, crate::told_to_stop("x"))))),
        (None, true, false, true, "", Err(crate::StepFault::Run(Stopped(Ended, crate::told_to_stop("x"))))),
        (None, false, false, false, "", Err(crate::StepFault::Tool(crate::MetFault {
            cause: "x was stopped at the 5 s deadline, with every process it started.".into(),
            fault: cjin_cases::ToolFault::new("build-timeout", "[limits] build = \"1m\" in jin.toml"), met: seen,
        }))),
    ] {
        let ended = crate::Ended {
            seen, status, stdout: stdout.into(), stderr: String::new(), limit, bounded,
            cut, held: false, stop: stopped.then_some(Ended), fault: None,
            limit_met: (status.is_none() && !bounded && !stopped).then_some(seen),
        };
        assert_eq!(ended.output("x", "build-timeout"), expected, "{status:?} {bounded} {cut} {stopped}");
    }
}

#[test]
fn output_distinguishes_a_refusal_from_a_stopped_wait() {
    use std::time::Duration;

    let refused = crate::Ended::too_late(Duration::from_secs(5), false, Some(crate::StopKind::Refused)).unwrap()
        .output("x", "build-timeout");
    assert_eq!(refused, Err(Stopped(crate::StopKind::Refused, crate::refused_by_stop("x")).into()));

    let stopped = crate::Ended::from_drained(
        "x",
        (crate::WaitEnd::Stopped, false, None, std::time::Instant::now()),
        crate::Drained { stdout: vec![], stderr: vec![], held: false, holders: vec![] },
        Duration::from_secs(5),
        false,
        std::time::Instant::now() + Duration::from_secs(5),
    ).output("x", "build-timeout");
    assert_eq!(stopped, Err(Stopped(Ended, crate::told_to_stop("x")).into()));
}

#[test]
fn a_stopped_wait_is_named_by_the_end_that_came_first() {
    use crate::{RunFault, StopKind};
    use std::time::Duration;

    let bound = "x was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    let told = "x was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    for (label, ended_by, kind, message) in [
        ("bound first", Some(StopKind::Bound), StopKind::Bound, bound),
        ("stop first", Some(StopKind::Ended), StopKind::Ended, told),
    ] {
        let (status, stop) = crate::Ended::status_and_stop(crate::WaitEnd::Stopped, ended_by);
        let ended = crate::Ended {
            seen: std::time::Instant::now(), status, stdout: String::new(), stderr: String::new(), limit: Duration::from_secs(5), bounded: true,
            cut: false, held: false, stop, fault: None, limit_met: None,
        };
        assert_eq!(ended.output("x", "build-timeout"), Err(RunFault::Stopped(kind, message.into()).into()), "{label}");
    }
}

#[test]
fn too_late_refuses_by_the_end_that_came_first() {
    use crate::StopKind::{Bound, Refused};
    use std::time::Duration;

    let limit = Duration::from_secs(5);
    let bound = "x was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    let told = "x was not started, because Jin was told to stop; it runs again on the next call.";
    for (label, limit, bounded, refused, expected) in [
        ("bound first", Duration::ZERO, true, Some(Bound), Some((Bound, bound))),
        ("bound passed after the limit was read", limit, false, Some(Bound), Some((Bound, bound))),
        ("told first, bound passed since", Duration::ZERO, true, Some(Refused), Some((Refused, told))),
        ("no time left", Duration::ZERO, true, None, Some((Bound, bound))),
        ("time left", limit, true, None, None),
        ("a zero limit of its own", Duration::ZERO, false, None, None),
    ] {
        let got = crate::Ended::too_late(limit, bounded, refused).map(|ended| ended.output("x", "build-timeout"));
        assert_eq!(got, expected.map(|(kind, message)| Err(Stopped(kind, message.into()).into())),  "{label}");
    }
}

#[cfg(unix)]
#[test]
fn a_failing_child_that_prints_the_stop_phrase_is_a_failure() {
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;
    use std::time::Duration;

    let ended = crate::Ended {
        seen: std::time::Instant::now(), limit_met: None, status: Some(ExitStatus::from_raw(256)),
        stdout: crate::told_to_stop("cargo"),
        stderr: String::new(),
        limit: Duration::from_secs(5),
        bounded: false,
        cut: false,
        held: false,
        stop: None,
        fault: None,
    };
    let result = ended.output("cargo metadata", "listing-timeout");
    assert!(matches!(result, Err(crate::StepFault::Run(crate::RunFault::Failed(_)))), "{result:?}");
}

#[test]
fn from_drained_keeps_the_fault_it_is_given() {
    use std::time::{Duration, Instant};

    let met = crate::MetFault::new("x", "x -V", "boom", "tool-failed", Instant::now());
    for (name, fault) in [("a fault", Some(met.clone())), ("no fault", None)] {
        let ended = crate::Ended::from_drained(
            "x",
            (crate::WaitEnd::Deadline, true, fault.clone(), met.met),
            crate::Drained { stdout: vec![], stderr: vec![], held: false, holders: vec![] },
            Duration::from_secs(5),
            true,
            met.met,
        );
        assert_eq!(ended.fault, fault, "{name}");
    }
}

#[test]
fn own_timeout_is_met_at_the_wait_deadline_not_when_seen() {
    use std::time::{Duration, Instant};

    let deadline = Instant::now();
    let seen = deadline + Duration::from_secs(2);
    for reason in ["build-timeout", "listing-timeout"] {
        let ended = crate::Ended::from_drained(
            "x", (crate::WaitEnd::Deadline, false, None, seen),
            crate::Drained { stdout: vec![], stderr: vec![], held: false, holders: vec![] },
            Duration::from_secs(5), false, deadline,
        );
        assert_eq!(ended.seen, seen);
        let Err(crate::StepFault::Tool(fault)) = ended.output("x", reason) else { panic!("{reason}") };
        assert_eq!(fault.fault.reason, reason);
        assert_eq!(fault.met, deadline, "{reason}");
    }
}
