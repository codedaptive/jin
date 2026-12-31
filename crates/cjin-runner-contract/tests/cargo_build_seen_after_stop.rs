// codechi:test zit
#[path = "python/fixture.rs"]
mod fixture;

use cjin_execution::Execution;
use cjin_runner::{ListingError, Runner};
use cjin_runner_cargo::Cargo;
use cjin_tracer::{Traced, Tracer};
use std::{ffi::OsStr, fs, path::Path, sync::Mutex, time::{Duration, Instant}};

struct Ends {
    reply: Mutex<Option<Traced>>,
}

impl Tracer for Ends {
    fn trace(&self, _: &OsStr, _: &[String], _: &Path, _: &[String], _: &[(String, String)], _: Duration,
        _: Option<&Path>) -> Traced {
        let mut reply = self.reply.lock().unwrap().take().expect("unexpected command");
        cjin_runner::request_stop();
        std::thread::sleep(Duration::from_millis(5));
        reply.seen = Some(Instant::now());
        cjin_runner::note_run_end();
        reply
    }
}

#[test]
fn a_build_that_ends_on_its_own_after_the_stop_is_ended_and_counted() {
    fixture::fixture("cargo", &["sample/Cargo.toml", "sample/lib.rs"], |ctx| {
        let root = ctx.evaluator.top().join("sample");
        fs::write(root.join("Cargo.toml"), "[package]\nname='sample'\nversion='0.1.0'\n[lib]\npath='lib.rs'\n").unwrap();
        fs::write(root.join("lib.rs"), "").unwrap();
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let tracer = Ends {
            reply: Mutex::new(Some(Traced { code: Some(1), why: "exit 1".into(), ..Default::default() })),
        };
        let store = store_memory::Memory::default();
        let cargo = Cargo::new(Execution { tracer: &tracer, ..ctx }).with_build_reads(&store);
        cargo.workspace_meta("sample").unwrap();
        let before = cjin_runner::runs_ended();
        let error = cargo.list(&ctx.config.runners[0], "sample").err().unwrap();
        assert!(tracer.reply.lock().unwrap().is_none(), "the build never ran");
        match error {
            ListingError::Pending { message, stop: Some(cjin_runner::StopKind::Ended), .. } => assert_eq!(
                message,
                "the Cargo build was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."
            ),
            other => panic!("{other:?}"),
        }
        assert_eq!(cjin_runner::runs_ended() - before, 1, "a build that ended on its own after the request is a run Jin ended");
    });
}
