// codechi:test zut
use cjin_cases::RunnerConfig;
use cjin_discovery::discover_all;
use cjin_rows::{Row, WT};
use cjin_store::Inventories;
use runner_fake::Fake;
use store_memory::Memory;

#[test]
fn a_deadline_faults_its_root_and_the_bound_ends_the_call() {
    let db = Memory::default();
    let configs = [
        RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into()], program: None },
        RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["b".into()], program: None },
    ];
    let error = "4:swift build was stopped at the 360 s deadline, with every process it started.";
    let fault = Fake { listing_error: Some(cjin_runner::ListingError::Fatal(error.into())), ..Default::default() };
    let runner = Fake {
        rows: vec![Row::new(WT, "b", "1")],
        results: [("r:b/unit/lib::one".into(), Err(cjin_runner::RunError::unknown("r:b/unit/lib::one")))].into(),
        ..Default::default()
    };
    let discover = || discover_all(
        &configs, &Default::default(), &|kind| if kind == "swift" { &fault } else { &runner }, &|_, _| {}, &|_| "1".into(), &|_| "1".into(), &db, std::time::Duration::from_secs(360),
    );
    let (tests, listed, _, refused) = discover().unwrap();
    assert_eq!(refused.failed, ["s:a"]);
    assert_eq!(refused.faulted, [("s:a".to_string(), "swift build was stopped at the 360 s deadline, with every process it started.".to_string())]);
    assert!(refused.messages.is_empty());
    assert!(refused.fatal.is_none());
    assert_eq!(tests.iter().map(|test| test.id.as_str()).collect::<Vec<_>>(), ["r:b/unit/lib::one"]);
    assert_eq!(listed, ["r:b"]);
    assert!(db.inventories_of("s:a").unwrap().is_empty());
    cjin_runner::bound_invocation(std::time::Instant::now());
    let result = discover();
    assert!(result.is_ok(), "expected discovery to preserve the stop, got {result:?}");
    let (_, _, _, refused) = result.unwrap();
    let (source, text) = refused.stopped.unwrap();
    assert_eq!(source, "s:a");
    assert!(!text.starts_with("4:"), "{text}");
    assert!(text.contains("stopped at the bound"), "{text}");
    assert!(text.contains("s:a"), "{text}");
    assert!(!text.contains("r:b"), "{text}");
    assert_ne!(text, error);
    assert!(refused.faulted.is_empty());
}
