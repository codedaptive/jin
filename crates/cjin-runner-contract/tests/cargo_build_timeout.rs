// codechi:test rit
#[path = "python/fixture.rs"]
mod fixture;
use cjin_execution::Execution;
use cjin_cases::TestCase;
use cjin_runner::{ListingError, RunError, Runner};
use cjin_runner_cargo::Cargo;
use std::{fs, time::Instant};

#[test]
fn traced_build_distinguishes_listing_deadline_from_invocation_bound() {
    cjin_runner::set_limits(std::time::Duration::from_secs(30), std::time::Duration::from_secs(120));
    fixture::fixture("cargo", &["sample/Cargo.toml", "sample/lib.rs"], |ctx| {
        let root = ctx.evaluator.top().join("sample");
        fs::write(root.join("Cargo.toml"), "[package]\nname='sample'\nversion='0.1.0'\n[lib]\npath='lib.rs'\n").unwrap();
        fs::write(root.join("lib.rs"), "").unwrap();
        let tracer = tracer_fake::Fake::new([cjin_tracer::Traced { over_limit: true, ..Default::default() }]);
        let store = store_memory::Memory::default();
        let cargo = Cargo::new(Execution { tracer: &tracer, ..ctx }).with_build_reads(&store);
        cargo.workspace_meta("sample", None).unwrap();
        let case = TestCase::parse("r:sample/unit/sample::one", &ctx.config.runners[0]).unwrap();
        match cargo.run(&case) {
            Err(RunError::Fatal(message)) => {
                assert!(message.starts_with("4:"), "{message}");
                assert!(message.contains("tool fault: build-timeout"), "{message}");
            }
            other => panic!("a test's build past its deadline: {other:?}"),
        }
        for bounded in [false, true] {
            let tracer = tracer_fake::Fake::new([cjin_tracer::Traced { over_limit: true, ..Default::default() }]);
            let store = store_memory::Memory::default();
            let cargo = Cargo::new(Execution { tracer: &tracer, ..ctx }).with_build_reads(&store);
            cargo.workspace_meta("sample", None).unwrap();
            if bounded {
                cjin_runner::bound_invocation(Instant::now());
            }
            let error = cargo.list(&cjin_runner::ListingCall {
                runner: &ctx.config.runners[0],
                root: "sample",
                end: std::time::Instant::now() + std::time::Duration::from_secs(3600),
            }).err().unwrap();
            let started: Vec<_> = tracer.calls.lock().unwrap().iter().map(|call| call.args[0].clone()).collect();
            assert_eq!(started, if bounded { Vec::<String>::new() } else { vec!["build".to_string()] }, "bounded={bounded}");
            match error {
                ListingError::Pending { message, .. } if bounded => {
                    assert!(!message.starts_with("4:"), "{message}");
                    assert!(cjin_runner::at_bound(&message), "{message}");
                }
                ListingError::Fatal(message) if !bounded => {
                    assert!(message.starts_with("4:the Cargo build was stopped at the 120 s deadline"), "{message}");
                    assert!(message.contains("tool fault: listing-timeout"), "{message}");
                }
                other => panic!("bounded={bounded}: {other:?}"),
            }
        }
    });
}
