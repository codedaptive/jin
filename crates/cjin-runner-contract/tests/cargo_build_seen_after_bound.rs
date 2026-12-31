// codechi:test zit
#[path = "python/fixture.rs"]
mod fixture;
use cjin_execution::Execution;
use cjin_runner::{ListingError, Runner};
use cjin_runner_cargo::Cargo;
use cjin_tracer::{StartFault, Traced, Tracer};
use std::{ffi::OsStr, fs, path::Path, sync::Mutex, time::{Duration, Instant}};

struct Sleeping {
    wake: Mutex<Instant>,
    seen: Mutex<Option<Instant>>,
    reply: Mutex<Option<Traced>>,
}

impl Tracer for Sleeping {
    fn trace(&self, _: &OsStr, _: &[String], _: &Path, _: &[String], _: &[(String, String)], _: Duration,
        _: Option<&Path>) -> Traced {
        std::thread::sleep(self.wake.lock().unwrap().saturating_duration_since(Instant::now()));
        let mut reply = self.reply.lock().unwrap().take().expect("unexpected command");
        if reply.not_installed && reply.fault.is_none() {
            reply.fault = Some(StartFault {
                reason: "tool-missing".into(), cause: "not installed".into(), met: Instant::now(),
            });
        }
        let seen = *self.seen.lock().unwrap();
        if seen.is_some() || !reply.not_installed {
            reply.seen = Some(seen.unwrap_or_else(Instant::now));
        }
        reply
    }
}

#[test]
fn a_failed_build_is_judged_by_when_its_exit_is_seen() {
    fixture::fixture("cargo", &["sample/Cargo.toml", "sample/lib.rs"], |ctx| {
        let root = ctx.evaluator.top().join("sample");
        fs::write(root.join("Cargo.toml"), "[package]\nname='sample'\nversion='0.1.0'\n[lib]\npath='lib.rs'\n").unwrap();
        fs::write(root.join("lib.rs"), "").unwrap();
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let stale = "error: the lock file /w/Cargo.lock needs to be updated but --locked was passed to prevent this";
        let left_out = format!("error: failed to load manifest for workspace member `{}`", root.join("gone").display());
        let tracers = [
            Traced { code: Some(1), why: "exit 1".into(), ..Default::default() },
            Traced { code: Some(101), why: "exit 101".into(), output: format!("{left_out}\n{stale}"), ..Default::default() },
            Traced { code: Some(1), why: "exit 1".into(), ..Default::default() },
            Traced { not_installed: true, code: None, why: "cargo is not installed".into(), ..Default::default() },
            Traced { not_installed: true, code: None, why: "cargo is not installed".into(), ..Default::default() },
            Traced { not_installed: true, code: None, why: "cargo is not installed".into(), ..Default::default() },
        ].map(|reply| Sleeping { wake: Mutex::new(Instant::now()), seen: Mutex::new(None), reply: Mutex::new(Some(reply)) });
        let stores = [(); 6].map(|()| store_memory::Memory::default());
        let [before, after, delayed, missing_after, missing_before, missing_met_before_seen_after] = [0, 1, 2, 3, 4, 5].map(|i| {
            let cargo = Cargo::new(Execution { tracer: &tracers[i], ..ctx }).with_build_reads(&stores[i]);
            cargo.workspace_meta("sample").unwrap();
            cargo
        });
        let bound = Instant::now() + Duration::from_secs(3);
        *tracers[1].wake.lock().unwrap() = bound + Duration::from_millis(100);
        *tracers[2].wake.lock().unwrap() = bound + Duration::from_millis(100);
        *tracers[2].seen.lock().unwrap() = Some(bound - Duration::from_millis(100));
        *tracers[3].wake.lock().unwrap() = bound + Duration::from_millis(100);
        *tracers[5].wake.lock().unwrap() = bound + Duration::from_millis(100);
        *tracers[5].seen.lock().unwrap() = Some(bound + Duration::from_millis(100));
        tracers[5].reply.lock().unwrap().as_mut().unwrap().fault = Some(StartFault {
            reason: "tool-missing".into(), cause: "not installed".into(), met: bound - Duration::from_millis(100),
        });
        cjin_runner::bound_invocation(bound);

        let error = before.list(&ctx.config.runners[0], "sample").err().unwrap();
        assert!(tracers[0].reply.lock().unwrap().is_none(), "seen before the bound: the build never ran");
        match error {
            ListingError::Fatal(message) => {
                assert!(message.starts_with("1:"), "{message}");
            }
            other => panic!("seen before the bound: {other:?}"),
        }
        drop(before);

        let error = missing_before.list(&ctx.config.runners[0], "sample").err().unwrap();
        assert!(tracers[4].reply.lock().unwrap().is_none(), "missing before the bound: the build never ran");
        match error {
            ListingError::Pending { message, faults, stop: None, unkept: None, tracer_reason: None, .. } => {
                let [met]: [_; 1] = faults.try_into().unwrap();
                assert_eq!(met.fault.reason, "tool-missing");
                assert_eq!(message, met.cause);
                assert!(met.cause.contains("not installed"), "{message}");
                assert!(!message.contains(&cjin_runner::cut_text("the Cargo build")), "{message}");
            }
            other => panic!("missing before the bound: {other:?}"),
        }
        drop(missing_before);

        let delayed_error = std::thread::scope(|scope| {
            let delayed = scope.spawn(|| delayed.list(&ctx.config.runners[0], "sample").err().unwrap());
            scope.spawn(|| {
                let error = missing_met_before_seen_after.list(&ctx.config.runners[0], "sample").err().unwrap();
                assert!(Instant::now() > bound, "missing met before, seen after: returned before the bound");
                assert!(tracers[5].reply.lock().unwrap().is_none(), "missing met before, seen after: the build never ran");
                assert!(missing_met_before_seen_after.faults_left().is_empty());
                match error {
                    ListingError::Pending { message, faults, stop: None, unkept: None, tracer_reason: None, .. } => {
                        let [met]: [_; 1] = faults.try_into().unwrap();
                        assert_eq!(met.fault.reason, "tool-missing");
                        assert_eq!(message, met.cause);
                        assert!(met.cause.contains("not installed"), "{message}");
                        assert!(met.met < bound, "{:?}", met.met);
                        assert!(!message.contains(&cjin_runner::cut_text("the Cargo build")), "{message}");
                    }
                    other => panic!("missing met before the bound: {other:?}"),
                }
            });
            for (name, cargo, tracer, reason) in [
                ("exit 101 seen after", after, &tracers[1], None),
                ("missing cargo seen after", missing_after, &tracers[3], Some("tool-missing")),
            ] {
                let left_out = &left_out;
                scope.spawn(move || {
                    let error = cargo.list(&ctx.config.runners[0], "sample").err().unwrap();
                    let returned = Instant::now();
                    assert!(tracer.reply.lock().unwrap().is_none(), "{name}: the build never ran");
                    match error {
                        ListingError::Pending { message, stop, faults, .. } => {
                            assert!(!message.starts_with("1:"), "{name}: {message}");
                            assert_eq!(stop, Some(cjin_runner::StopKind::Bound), "{name}: {message}");
                            assert!(message.contains("the Cargo build was stopped at the bound --within gave this invocation. Give a larger --within, or none."), "{name}: {message}");
                            for classified in ["tool fault", left_out.as_str(), stale] {
                                assert!(!message.contains(classified), "{name}: {message}");
                            }
                            assert_eq!(faults.iter().map(|f| f.fault.reason.as_str()).collect::<Vec<_>>(), reason.as_slice(), "{name}");
                            for fault in faults {
                                assert!((bound..=returned).contains(&fault.met), "{name}: {:?}", fault.met);
                            }
                        }
                        other => panic!("{name}: {other:?}"),
                    }
                });
            }
            delayed.join().unwrap()
        });
        assert!(tracers[2].reply.lock().unwrap().is_none(), "seen before, returned after: the build never ran");
        match delayed_error {
            ListingError::Fatal(message) => {
                assert!(message.starts_with("1:"), "{message}");
            }
            other => panic!("seen before, returned after: {other:?}"),
        }
    });
}
