// codechi:test zit
use cjin_cases::RunnerConfig;
use cjin_discovery::MissingStore;
use cjin_runner::ListingError;
use runner_fake::Fake;
use store_memory::Memory;

#[test]
fn listing_tracer_fault_keeps_the_diagnosis_separate() {
    let configs = [RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None }];
    let runner = Fake {
        listing_error: Some(ListingError::Pending { faults: vec![], stop: None,
            message: "trace failed\nno events\nlisting incomplete".into(), tracer_reason: Some("trace failed\nno events\nlisting incomplete".into()), tests: vec![],
            unkept: None,
        }),
        ..Default::default()
    };
    let (_, _, _, refused) = cjin_discovery::discover_picked(
        &configs, &configs, &|_| &runner, &|_| {}, &|_| "1".into(), &MissingStore::new(&Memory::default()), &|_| false,
    ).unwrap();
    assert_eq!(refused.tracer_faulted, ["py:a"]);
    assert!(refused.messages.contains(&"py:a: trace failed\nno events\nlisting incomplete".into()));
    assert!(refused.faulted.is_empty());
}
