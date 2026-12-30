// codechi:test zit
#[path = "python/fixture.rs"]
mod fixture;

use cjin_execution::Execution;
use cjin_runner::{ListingError, Runner};
use cjin_runner_cargo::Cargo;
use cjin_tracer::{Traced, Tracer};
use std::{ffi::OsStr, fs, path::Path, time::{Duration, Instant}};

struct Limit(Instant);

impl Tracer for Limit {
    fn trace(&self, _: &OsStr, _: &[String], _: &Path, _: &[String], _: &[(String, String)], _: Duration,
        _: Option<&Path>) -> Traced {
        cjin_runner::request_stop();
        Traced { over_limit: Some(self.0), code: Some(0), seen: Some(Instant::now()), ..Default::default() }
    }
}

#[test]
fn build_limit_wins_before_a_later_stop() {
    fixture::fixture("cargo", &["sample/Cargo.toml", "sample/lib.rs"], |ctx| {
        let root = ctx.evaluator.top().join("sample");
        fs::write(root.join("Cargo.toml"), "[package]\nname='sample'\nversion='0.1.0'\n[lib]\npath='lib.rs'\n").unwrap();
        fs::write(root.join("lib.rs"), "").unwrap();
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let store = store_memory::Memory::default();
        let tracer = Limit(Instant::now() - Duration::from_secs(1));
        let cargo = Cargo::new(Execution { tracer: &tracer, ..ctx }).with_build_reads(&store);
        cargo.workspace_meta("sample").unwrap();
        let before = cjin_runner::runs_ended();
        let error = cargo.list(&ctx.config.runners[0], "sample").err().unwrap();
        match error {
            ListingError::Pending { faults, stop: None, .. } => {
                let [met]: [_; 1] = faults.try_into().unwrap();
                assert_eq!(met.met, tracer.0);
                assert_eq!(met.fault.reason, "build-timeout");
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(cjin_runner::runs_ended(), before);
    });
}
