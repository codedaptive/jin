// codechi:test zit
#[path = "python/fixture.rs"]
mod fixture;
mod faults_left;

use cjin_execution::Execution;
use cjin_runner_cargo::Cargo;
use cjin_tracer::{StartFault, Traced, Tracer};
use std::{ffi::OsStr, fs, path::Path, sync::Mutex, time::{Duration, Instant}};

struct MissingAfterBound {
    wake: Mutex<Instant>,
    called: Mutex<bool>,
}

impl Tracer for MissingAfterBound {
    fn trace(&self, _: &OsStr, _: &[String], _: &Path, _: &[String], _: &[(String, String)], _: Duration,
        _: Option<&Path>) -> Traced {
        std::thread::sleep(self.wake.lock().unwrap().saturating_duration_since(Instant::now()));
        *self.called.lock().unwrap() = true;
        Traced {
            not_installed: true,
            why: "cargo is not installed".into(),
            fault: Some(StartFault { reason: "tool-missing".into(), cause: "not installed".into(), met: Instant::now() }),
            ..Default::default()
        }
    }
}

#[test]
fn faults_left_after_a_cargo_build_is_cut() {
    fixture::fixture("cargo", &["sample/Cargo.toml", "sample/lib.rs"], |ctx| {
        let root = ctx.evaluator.top().join("sample");
        fs::write(root.join("Cargo.toml"), "[package]\nname='sample'\nversion='0.1.0'\n[lib]\npath='lib.rs'\n").unwrap();
        fs::write(root.join("lib.rs"), "").unwrap();
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let tracer = MissingAfterBound { wake: Mutex::new(Instant::now()), called: Mutex::new(false) };
        let store = store_memory::Memory::default();
        let runner = Cargo::new(Execution { tracer: &tracer, ..ctx }).with_build_reads(&store);
        runner.workspace_meta("sample").unwrap();
        faults_left::check(&runner, None);
        let bound = Instant::now() + Duration::from_millis(500);
        *tracer.wake.lock().unwrap() = bound + Duration::from_millis(100);
        cjin_runner::bound_invocation(bound);
        runner.prebuild_cargo(&["sample".into()]);
        let returned = Instant::now();
        assert!(*tracer.called.lock().unwrap(), "the Cargo build was not traced");
        faults_left::check(&runner, Some(("tool-missing", bound, returned)));
    });
}
