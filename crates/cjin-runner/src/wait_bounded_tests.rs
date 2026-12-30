// codechi:test zut
#[cfg(unix)]
#[test]
fn an_own_exit_seen_after_the_bound_is_the_bounds_stop() {
    use crate::wait_bounded::wait_bounded;
    use crate::{RunFault, ScriptedWait, StopKind, WaitEnd};
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;
    use std::time::{Duration, Instant};

    let passed = Some(Instant::now() - Duration::from_secs(1));
    let ahead = Some(Instant::now() + Duration::from_secs(60));
    for (name, raw, bound, listing, stderr, expected) in [
        ("failed build seen after", 256, passed, false, "", Err("bound")),
        ("a stale lock seen after the bound is cut with no output", 256, passed, false,
            "error: the lock file /w/Cargo.lock needs to be updated but --locked was passed to prevent this", Err("bound")),
        ("failed listing seen after", 256, passed, true, "", Err("bound")),
        ("successful build seen after", 0, passed, false, "", Err("bound")),
        ("failed listing seen before", 256, ahead, true, "", Err("failed")),
        ("successful build seen before", 0, ahead, false, "", Ok("out")),
        ("signalled build seen after", 9, passed, false, "", Err("bound")),
        ("signalled build seen before", 9, ahead, false, "", Err("failed")),
        ("failed build with no bound", 256, None, false, "", Err("failed")),
    ] {
        let mut child = ScriptedWait { answers: [Ok(Some(ExitStatus::from_raw(raw)))].into(), ..Default::default() };
        let seen = Instant::now();
        let (end, cut) = wait_bounded(child.wait(None, || (false, false)).0, bound, seen).unwrap();
        assert_eq!(cut, expected == Err("bound"), "{name}");
        let drained = crate::Drained {
            stdout: b"out".to_vec(), stderr: stderr.as_bytes().to_vec(), held: false, holders: vec![],
        };
        let limit = Duration::from_secs(5);
        let ended = crate::Ended::from_drained("x", (end, cut, None, seen), drained, limit, cut, seen + limit);
        let result = ended.build_output("x", if listing { "listing-timeout" } else { "build-timeout" });
        match expected {
            Ok(text) => assert_eq!(result, Ok(text.to_owned()), "{name}"),
            Err("bound") => assert_eq!(result, Err(RunFault::Stopped(StopKind::Bound,
                "x was stopped at the bound --within gave this invocation. Give a larger --within, or none.".into()).into()), "{name}"),
            Err(_) => {
                let Err(crate::StepFault::Run(RunFault::Failed(error))) = result else { panic!("{name}: {result:?}") };
                assert!(error.starts_with("1:"), "{name}: {error}");
                assert_eq!(error.contains("signal SIGKILL"), raw == 9, "{name}: {error}");
            }
        }
    }
    let mut child = ScriptedWait { answers: [Ok(None), Ok(None)].into(), ..Default::default() };
    let own_stop = wait_bounded(child.wait(passed, || (false, false)).0, passed, Instant::now());
    assert_eq!(own_stop, Ok((WaitEnd::Deadline, false)), "Jin's own stop");
    let mut child = ScriptedWait { answers: [Err(std::io::Error::other("boom"))].into(), ..Default::default() };
    assert_eq!(wait_bounded(child.wait(None, || (false, false)).0, passed, Instant::now()),
        Ok((WaitEnd::Deadline, true)), "a wait error after the bound");
    assert_eq!(child.stops, 1, "a wait error after the bound");
}
