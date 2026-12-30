#![cfg(unix)]
#[path = "swift/fake.rs"]
mod fake;
#[path = "../../cjin-execution/tests/support/legacy_watcher.rs"]
mod legacy_watcher;

use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::{ListingError, Runner};
use cjin_runner_swift::Swift;
use cjin_tracer_procio::Procio;
use fake::{config, driver, tree, Answer};
use std::fs;

#[test]
fn listing_rejects_a_manifest_rewritten_during_listing() {
    let mut failed = Vec::new();
    for (rewrite, fail) in [(false, false), (true, false), (true, true)] {
        let row = std::panic::catch_unwind(|| {
            let tmp = tempfile::tempdir().unwrap();
            let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
            let tracked = tree(&top, &[
                ("app/Package.swift", "import PackageDescription\n"),
                ("app/Sources/A/A.swift", "let value = 1\n"),
                ("app/Tests/ATests/T.swift", "import A\n"),
            ]);
            let described = r#"{"dependencies": [], "products": [], "targets": [
                {"c99name":"ATests","name":"ATests","path":"Tests/ATests","sources":["T.swift"],"target_dependencies":["A"],"type":"test"},
                {"c99name":"A","name":"A","path":"Sources/A","sources":["A.swift"],"type":"library"}]}"#;
            let dumped = r#"{"dependencies": [], "products": [], "targets": [
                {"name":"ATests","type":"test","path":null,"exclude":[],"dependencies":[{"byName":["A",null]}]},
                {"name":"A","type":"regular","path":null,"exclude":[],"dependencies":[]}]}"#;
            let (program, _) = driver(&top, &[Answer { root: "app", described: Some(described.into()), dumped: Some(dumped.into()) }], "", "");
            if rewrite {
                fs::write(top.join("fake-swift/list.sh"), format!("printf 'import PackageDescription\\n' > '{}'\n{}", top.join("app/Package.swift").display(), if fail { "exit 1\n" } else { "" })).unwrap();
            }
            let (config, jin) = config(&["app"], &program);
            let state = top.join("state");
            let evaluator = Evaluator::new(&top).excluding(state.clone()).set_up().unwrap();
            let events = |_| {
                let path = top.join("app/Package.swift");
                fs::write(&path, fs::read(&path).unwrap()).unwrap();
                cjin_rows::WatchedChanges { written: ["app/Package.swift".to_string()].into(), ..Default::default() }
            };
            let watcher = legacy_watcher::LegacyWatcher(&events);
            let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: if fail { Some(&watcher) } else { None }, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
            let ting = ting_fake::Fake::default();
            tracer_fake::settle(&top, Some(&state));
            let result = Swift::new(ctx, Some(&ting)).list(&config, "app");
            if fail {
                assert!(matches!(result, Err(ListingError::Pending { unkept: Some(cjin_runner::Unkept::Changed(_)), stop: None, .. })), "expected changed listing: {:?}", result.err());
            } else if rewrite {
                assert!(matches!(result, Err(ListingError::Pending { unkept: Some(cjin_runner::Unkept::Changed(ref file)), .. }) if file == "app/Package.swift"), "expected changed manifest");
            } else {
                assert!(result.is_ok(), "expected unchanged listing: {:?}", result.err());
            }
        });
        if row.is_err() { failed.push((rewrite, fail)); }
    }
    assert!(failed.is_empty(), "failed rewrite rows: {failed:?}");
}
