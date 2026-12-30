// codechi:test rit
#[path = "python/fixture.rs"]
mod fixture;
use cjin_execution::Execution;
use cjin_cases::TestCase;
use cjin_runner::{Ending, ListingError, RunError, Runner};
use cjin_runner_cargo::Cargo;
use std::{fs, time::{Duration, Instant}};

#[test]
fn traced_build_distinguishes_listing_deadline_from_invocation_bound() {
    fixture::fixture("cargo", &["sample/Cargo.toml", "sample/lib.rs"], |ctx| {
        let root = ctx.evaluator.top().join("sample");
        fs::write(root.join("Cargo.toml"), "[package]\nname='sample'\nversion='0.1.0'\n[lib]\npath='lib.rs'\n").unwrap();
        fs::write(root.join("lib.rs"), "").unwrap();
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let deadline = Instant::now() + Duration::from_secs(360);
        let tracer = tracer_fake::Fake::new([cjin_tracer::Traced {
            over_limit: Some(deadline), seen: Some(deadline + Duration::from_secs(45)), ..Default::default()
        }]);
        let store = store_memory::Memory::default();
        let cargo = Cargo::new(Execution { tracer: &tracer, ..ctx }).with_build_reads(&store);
        cargo.workspace_meta("sample").unwrap();
        let case = TestCase::parse("r:sample/unit/sample::one", &ctx.config.runners[0]).unwrap();
        match cargo.run(&case) {
            Err(RunError { ending: Ending::Fatal(cause), faults, .. }) => {
                let [met] = faults.as_slice() else { panic!("{faults:?}") };
                assert_eq!(met.met, deadline);
                assert_eq!(cause, "the Cargo build was stopped at the 360 s deadline, with every process it started.");
                assert_eq!(met.cause, cause);
                assert_eq!(met.fault.reason, "build-timeout");
                assert_eq!(met.fault.slower_path, "[limits] build = \"12m\" in jin.toml");
            }
            other => panic!("a test's build past its deadline: {other:?}"),
        }
        for bounded in [false, true] {
            let deadline = Instant::now() + Duration::from_secs(if bounded { 300 } else { 360 });
            let tracer = tracer_fake::Fake::new([cjin_tracer::Traced {
                over_limit: Some(deadline), seen: Some(deadline + Duration::from_secs(45)), ..Default::default()
            }]);
            let store = store_memory::Memory::default();
            let cargo = Cargo::new(Execution { tracer: &tracer, ..ctx }).with_build_reads(&store);
            cargo.workspace_meta("sample").unwrap();
            if bounded {
                cjin_runner::bound_invocation(deadline);
            }
            let error = cargo.list(&ctx.config.runners[0], "sample").err().unwrap();
            assert_eq!(tracer.calls.lock().unwrap()[0].args[0], "build");
            if bounded {
                assert!(tracer.calls.lock().unwrap()[0].limit <= Duration::from_secs(300));
            }
            match error {
                ListingError::Pending { message, stop: Some(cjin_runner::StopKind::Bound), .. } if bounded => {
                    assert!(!message.starts_with("4:"), "{message}");
                }
                ListingError::Pending { message, faults, stop: None, unkept: None, tracer_reason: None, .. } if !bounded => {
                    let [met]: [_; 1] = faults.try_into().unwrap();
                    assert_eq!(met.met, deadline);
                    assert_eq!(message, met.cause);
                    assert_eq!(met.fault.reason, "build-timeout");
                    assert_eq!(met.cause, "the Cargo build was stopped at the 360 s deadline, with every process it started.");
                }
                other => panic!("bounded={bounded}: {other:?}"),
            }
        }
    });
}
