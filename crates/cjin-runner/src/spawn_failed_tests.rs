// codechi:test zut
use crate::spawn_failed;
use std::io::{Error, ErrorKind};
use std::time::{Duration, Instant};

#[test]
fn a_spawn_error_is_a_cut_with_its_fault_only_once_the_bound_has_passed() {
    let cmd = crate::cmd("jin-no-such-program-for-tests", &[], std::path::Path::new("."), &[]);
    let limit = Duration::from_secs(5);
    for (kind, reason, cause, text) in [
        (ErrorKind::NotFound, "tool-missing", "jin-no-such-program-for-tests: jin-no-such-program-for-tests: not installed",
            "4:jin-no-such-program-for-tests: jin-no-such-program-for-tests: not installed\n\
             tool fault: tool-missing; slower path: jin-no-such-program-for-tests installed, then the same command"),
        (ErrorKind::PermissionDenied, "tool-failed", "jin-no-such-program-for-tests: jin-no-such-program-for-tests: permission denied",
            "4:jin-no-such-program-for-tests: jin-no-such-program-for-tests: permission denied\n\
             tool fault: tool-failed; slower path: jin-no-such-program-for-tests run by hand until it answers, then the same command"),
    ] {
        for (name, deadline) in [("ahead", Some(Instant::now() + Duration::from_secs(60))), ("none", None)] {
            let failed = spawn_failed(&cmd, Error::from(kind), deadline, limit);
            assert_eq!(failed.err().map(|met| met.fault.error(&met.cause)).as_deref(), Some(text), "{kind:?} {name}");
        }

        let deadline = Instant::now();
        let ended = spawn_failed(&cmd, Error::from(kind), Some(deadline), limit).unwrap();
        let fault = ended.fault.clone().unwrap();
        assert_eq!(ended.seen, fault.met);
        assert_eq!(fault.fault.reason, reason, "{kind:?}");
        assert_eq!(fault.cause, cause, "{kind:?}");
        assert!(fault.met >= deadline && fault.met <= Instant::now(), "{kind:?}");
        assert_eq!((ended.status, ended.stop, ended.held), (None, None, false), "{kind:?}");
        assert_eq!(
            ended.output("x", "build-timeout"),
            Err(crate::RunFault::Stopped(crate::StopKind::Bound,
                "x was stopped at the bound --within gave this invocation. Give a larger --within, or none.".into()).into()),
            "{kind:?}",
        );
    }
}
