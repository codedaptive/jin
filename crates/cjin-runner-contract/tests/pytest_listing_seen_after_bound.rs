// codechi:test zit
#[path = "python/fixture.rs"]
mod fixture;

use cjin_execution::Execution;
use cjin_runner::{ListingError, Runner};
use cjin_runner_pytest::Pytest;
use cjin_tracer::{StartFault, Traced, Tracer};
use std::{ffi::OsStr, path::Path, sync::Mutex, time::{Duration, Instant}};

struct Sleeping {
    wake: Instant,
    seen: Option<Instant>,
    reply: Mutex<Option<Traced>>,
}

impl Tracer for Sleeping {
    fn trace(&self, _: &OsStr, _: &[String], _: &Path, _: &[String], _: &[(String, String)], _: Duration,
        _: Option<&Path>) -> Traced {
        std::thread::sleep(self.wake.saturating_duration_since(Instant::now()));
        let mut reply = self.reply.lock().unwrap().take().expect("unexpected command");
        if reply.not_installed && reply.fault.is_none() {
            reply.fault = Some(StartFault {
                reason: "tool-missing".into(), cause: "not installed".into(), met: Instant::now(),
            });
        }
        if self.seen.is_some() || (!reply.not_installed && reply.code.is_some()) {
            reply.seen = Some(self.seen.unwrap_or_else(Instant::now));
        }
        reply
    }
}

#[test]
fn a_listing_is_judged_by_when_its_exit_is_seen() {
    fixture::fixture("pytest", &[], |ctx| {
        let bound = Instant::now() + Duration::from_secs(3);
        cjin_runner::bound_invocation(bound);
        let at_bound = "Listing sample was stopped at the bound --within gave this invocation. Give a larger --within, or none.";
        let missing = || Traced { not_installed: true, code: None, why: "python3 is not installed".into(), ..Default::default() };
        let after = bound + Duration::from_millis(100);
        std::thread::scope(|scope| {
            let cases = [
                ("failure seen before", Traced { code: Some(1), ..Default::default() }, Instant::now(), None,
                    "1:Listing sample failed (exit 1)", false, None),
                ("missing python seen before", missing(), Instant::now(), None, "not installed", true, Some("tool-missing")),
                ("complete answer seen after", Traced { code: Some(5), ..Default::default() }, after, None, at_bound, false, None),
                ("exit seen before, returned after", Traced { code: Some(1), ..Default::default() }, after,
                    Some(bound - Duration::from_millis(100)), "1:Listing sample failed (exit 1)", false, None),
                ("missing python seen after", missing(), after, None, at_bound, false, Some("tool-missing")),
                ("missing python met before, seen after", Traced {
                    fault: Some(StartFault { reason: "tool-missing".into(), cause: "not installed".into(),
                        met: bound - Duration::from_millis(100) }), ..missing()
                }, after, Some(after), "not installed", true, Some("tool-missing")),
                ("start fault met before, exit seen after", Traced {
                    code: Some(1), fault: Some(StartFault { reason: "tool-failed".into(), cause: "lost".into(),
                        met: bound - Duration::from_millis(100) }), ..Default::default()
                }, after, Some(after), "lost", true, Some("tool-failed")),
                ("start fault met before, no exit seen", Traced {
                    code: None, fault: Some(StartFault { reason: "tool-failed".into(), cause: "lost".into(),
                        met: Instant::now() }), ..Default::default()
                }, Instant::now(), None, "lost", true, Some("tool-failed")),
            ];
            let handles: Vec<_> = cases.into_iter().map(|(name, reply, wake, seen, expected, missing_tool, reason)| scope.spawn(move || {
                let tracer = Sleeping { wake, seen, reply: Mutex::new(Some(reply)) };
                let pytest = Pytest::new(Execution { tracer: &tracer, ..ctx });
                let error = pytest.list(&ctx.config.runners[0], "sample").err().expect(name);
                let returned = Instant::now();
                if name == "missing python met before, seen after" {
                    assert!(returned > bound, "{name}: returned before the bound");
                    assert!(pytest.faults_left().is_empty(), "{name}: fault carried as a cut");
                    let (message, stop) = match &error {
                        ListingError::Fatal(message) | ListingError::Failed { message, .. } => (message, None),
                        ListingError::Pending { message, stop, .. } => (message, *stop),
                        ListingError::FatalTool(met) => panic!("{name}: unexpected fatal tool fault: {met:?}"),
                    };
                    assert_ne!(stop, Some(cjin_runner::StopKind::Bound), "{name}: {message}");
                    assert!(!message.contains(&cjin_runner::cut_text("Listing sample")), "{name}: {message}");
                }
                assert!(tracer.reply.lock().unwrap().is_none(), "{name}: listing never ran");
                match error {
                    ListingError::Pending { message, faults, stop: None, unkept: None, tracer_reason: None, .. } if missing_tool => {
                        let [met]: [_; 1] = faults.try_into().unwrap();
                        let python = fixture::PYTHON;
                        assert_eq!(message, met.cause, "{name}");
                        assert_eq!(met.cause, format!("{python}: {python} --collect-only sample: {expected}"), "{name}");
                        assert_eq!(Some(met.fault.reason.as_str()), reason, "{name}");
                    }
                    ListingError::Pending { message, stop, faults, tracer_reason: None, .. } if !missing_tool => {
                        assert_eq!(message, expected, "{name}");
                        if wake > bound && seen.is_none() {
                            assert_eq!(stop, Some(cjin_runner::StopKind::Bound), "{name}: {message}");
                            assert!(!message.contains("tool fault"), "{name}: {message}");
                        }
                        assert_eq!(faults.iter().map(|f| f.fault.reason.as_str()).collect::<Vec<_>>(), reason.as_slice(), "{name}");
                        for fault in faults {
                            assert!((bound..=returned).contains(&fault.met), "{name}: {:?}", fault.met);
                        }
                    }
                    ListingError::Fatal(message) if !missing_tool && reason.is_none() => assert_eq!(message, expected, "{name}"),
                    other => panic!("{name}: {other:?}"),
                }
            })).collect();
            for handle in handles { handle.join().unwrap(); }
        });
    });
}
