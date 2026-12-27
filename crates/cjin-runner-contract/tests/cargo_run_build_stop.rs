// codechi:test zit
#[path = "python/fixture.rs"]
mod fixture;

use cjin_cases::TestCase;
use cjin_execution::Execution;
use cjin_runner::{Ending, RunError, Runner, StopKind};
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
fn a_stopped_build_before_a_test_run_is_not_started_but_is_counted_as_ended() {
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
        let case = TestCase::parse("r:sample/unit/sample::test", &ctx.config.runners[0]).unwrap();
        let before = cjin_runner::runs_ended();
        let result = cargo.run_file(&[&case]);
        assert!(tracer.reply.lock().unwrap().is_none(), "the build never ran");
        assert_eq!(result, Err(RunError::from(Ending::NeverStarted {
            message: "the Cargo build was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.".into(),
            stop: StopKind::Ended,
        })));
        assert_eq!(cjin_runner::runs_ended() - before, 1);
    });
}
