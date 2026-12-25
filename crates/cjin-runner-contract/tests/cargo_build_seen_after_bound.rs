// codechi:test zit
#[path = "python/fixture.rs"]
mod fixture;
use cjin_execution::Execution;
use cjin_runner::{ListingError, Runner};
use cjin_runner_cargo::Cargo;
use cjin_tracer::{Traced, Tracer};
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
        reply.seen = Some(self.seen.lock().unwrap().unwrap_or_else(Instant::now));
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
        ].map(|reply| Sleeping { wake: Mutex::new(Instant::now()), seen: Mutex::new(None), reply: Mutex::new(Some(reply)) });
        let stores = [(); 3].map(|()| store_memory::Memory::default());
        let [before, after, delayed] = [0, 1, 2].map(|i| {
            let cargo = Cargo::new(Execution { tracer: &tracers[i], ..ctx }).with_build_reads(&stores[i]);
            cargo.workspace_meta("sample").unwrap();
            cargo
        });
        let bound = Instant::now() + Duration::from_secs(3);
        *tracers[1].wake.lock().unwrap() = bound + Duration::from_millis(100);
        *tracers[2].wake.lock().unwrap() = bound + Duration::from_millis(100);
        *tracers[2].seen.lock().unwrap() = Some(bound - Duration::from_millis(100));
        cjin_runner::bound_invocation(bound);

        let error = before.list(&ctx.config.runners[0], "sample").err().unwrap();
        assert!(tracers[0].reply.lock().unwrap().is_none(), "seen before the bound: the build never ran");
        match error {
            ListingError::Fatal(message) => {
                assert!(message.starts_with("1:"), "{message}");
                assert!(!cjin_runner::at_bound(&message), "{message}");
            }
            other => panic!("seen before the bound: {other:?}"),
        }
        drop(before);

        let (error, delayed_error) = std::thread::scope(|scope| {
            let after = scope.spawn(|| after.list(&ctx.config.runners[0], "sample").err().unwrap());
            let delayed = scope.spawn(|| delayed.list(&ctx.config.runners[0], "sample").err().unwrap());
            (after.join().unwrap(), delayed.join().unwrap())
        });
        assert!(tracers[2].reply.lock().unwrap().is_none(), "seen before, returned after: the build never ran");
        match delayed_error {
            ListingError::Fatal(message) => {
                assert!(message.starts_with("1:"), "{message}");
                assert!(!cjin_runner::at_bound(&message), "{message}");
            }
            other => panic!("seen before, returned after: {other:?}"),
        }
        assert!(tracers[1].reply.lock().unwrap().is_none(), "seen after the bound: the build never ran");
        match error {
            ListingError::Pending { message, .. } => {
                assert!(!message.starts_with("1:"), "{message}");
                assert!(cjin_runner::at_bound(&message), "{message}");
                assert!(message.contains("the Cargo build was stopped at the bound --within gave this invocation. Give a larger --within, or none."), "{message}");
                for classified in ["tool fault", &left_out, stale] {
                    assert!(!message.contains(classified), "{message}");
                }
            }
            other => panic!("seen after the bound: {other:?}"),
        }
    });
}
