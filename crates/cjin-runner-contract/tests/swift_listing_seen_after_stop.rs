// codechi:test zit
#![cfg(unix)]
#[path = "swift/fake.rs"]
mod fake;

use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::{ListingError, Runner, StopKind};
use cjin_runner_swift::Swift;
use cjin_tracer_procio::Procio;
use fake::{config, driver, tree, Answer};
use std::{fs, time::{Duration, Instant}};

#[test]
fn swift_listing_end_is_judged_against_the_stop() {
    let tmp = tempfile::tempdir().unwrap();
    let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let tracked = tree(&top, &[
        ("app/Package.swift", "import PackageDescription\n"),
        ("app/Sources/A/A.swift", "let value = 1\n"),
        ("app/Tests/ATests/T.swift", "import A\n"),
    ]);
    let described = r#"{"dependencies": [], "products": [], "targets": [
        {"c99name": "ATests", "name": "ATests", "path": "Tests/ATests", "sources": ["T.swift"], "target_dependencies": ["A"], "type": "test"},
        {"c99name": "A", "name": "A", "path": "Sources/A", "sources": ["A.swift"], "type": "library"}]}"#;
    let dumped = r#"{"dependencies": [], "products": [], "targets": [
        {"name": "ATests", "type": "test", "path": null, "exclude": [], "dependencies": [{"byName": ["A", null]}]},
        {"name": "A", "type": "regular", "path": null, "exclude": [], "dependencies": []}]}"#;
    let (program, _) = driver(&top, &[Answer {
        root: "app", described: Some(described.into()), dumped: Some(dumped.into()),
    }], "", "");
    let (config, jin) = config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone()).set_up().unwrap();
    let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let ting = ting_fake::Fake::default();
    tracer_fake::settle(&top, Some(state.as_path()));
    assert!(Swift::new(ctx, Some(&ting)).list(&config, "app").is_ok());
    let marker = top.join("marker");
    let go = top.join("go");
    fs::write(top.join("fake-swift/list.sh"), format!(
        "trap '' TERM\n: > '{marker}'\nend=$(( $(date +%s) + 30 ))\nwhile [ ! -f '{go}' ]; do\n  [ \"$(date +%s)\" -lt \"$end\" ] || exit 2\ndone\n",
        marker = marker.display(), go = go.display()
    )).unwrap();
    let (cancel, cancelled) = std::sync::mpsc::channel::<()>();
    let stop = std::thread::spawn(move || {
        let until = Instant::now() + Duration::from_secs(60);
        while !marker.exists() {
            if cancelled.try_recv().is_ok() || Instant::now() >= until { return false; }
            std::thread::yield_now();
        }
        cjin_runner::request_stop();
        fs::write(go, "go").unwrap();
        true
    });
    let before = cjin_runner::runs_ended();
    let result = Swift::new(ctx, Some(&ting)).list(&config, "app");
    let _ = cancel.send(());
    assert!(stop.join().unwrap(), "listing did not reach its child");
    let error = result.err();
    assert!(matches!(error, Some(ListingError::Pending { stop: Some(StopKind::Ended), .. })), "{error:?}");
    assert_eq!(cjin_runner::runs_ended() - before, 1);
}
