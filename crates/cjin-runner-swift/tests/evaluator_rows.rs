// codechi:test rit
#![cfg(unix)]

use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_rows::{UNREADABLE, WT};
use cjin_runner::Runner;
use cjin_runner_swift::Swift;
use cjin_ting::Declaration;
use cjin_tracer_procio::Procio;
use std::{fs, os::unix::fs::PermissionsExt};

#[path = "../../cjin-runner-contract/tests/swift/fake.rs"]
mod fake;

#[test]
fn swift_list_records_evaluator_states_for_covered_source_files() {
    let tmp = tempfile::tempdir().unwrap();
    let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let source = "app/Tests/ATests/ATests.swift";
    let tracked = fake::tree(&top, &[("app/Package.swift", "package\n"), (source, "x")]);
    let described = r#"{"dependencies": [], "products": [], "targets": [
        {"c99name": "ATests", "name": "ATests", "path": "Tests/ATests", "sources": ["ATests.swift"], "type": "test"}]}"#;
    let dumped = r#"{"dependencies": [], "products": [], "targets": [
        {"name": "ATests", "type": "test", "path": "Tests/ATests", "exclude": [], "dependencies": []}]}"#;
    let (program, _) = fake::driver(&top, &[fake::Answer {
        root: "app", described: Some(described.into()), dumped: Some(dumped.into()),
    }], "ATests.ATests/testA\n", "");
    let (runner_config, config) = fake::config(&["app"], &program);
    let ting = ting_fake::Fake {
        declarations: [("testA".into(), vec![Declaration {
            path: source.into(), qualified: "ATests::testA".into(),
        }])].into_iter().collect(),
        ..Default::default()
    };
    for (label, mode, expected) in [
        ("regular", 0o644, Some("c1b0730e0133447badcfd47fd144e254807b06e1")),
        ("executable", 0o755, Some("c1b0730e0133447badcfd47fd144e254807b06e1+x")),
        ("unreadable", 0o000, None),
    ] {
        fs::set_permissions(top.join(source), fs::Permissions::from_mode(mode)).unwrap();
        tracer_fake::settle(&top, Some(&top.join("state")));
        let state = top.join("state").join(label);
        let evaluator = Evaluator::new(&top).excluding(state.clone());
        let context = Execution {
            config: &config, tracked: &tracked, evaluator: &evaluator, state: &state,
            tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
        };
        let runner = Swift::new(context, Some(&ting));
        let listed = runner.list(&runner_config, "app");
        fs::set_permissions(top.join(source), fs::Permissions::from_mode(0o644)).unwrap();
        let listed = listed.unwrap();
        assert_eq!(listed.tests, ["r:app/Tests/ATests/ATests.swift::ATests.ATests/testA"], "{label}");
        let rows: Vec<_> = listed.rows.iter().filter(|row| row.kind == WT && row.name == source).collect();
        assert_eq!(rows.len(), 1, "{label}: {:?}", listed.rows);
        match expected {
            Some(hash) => assert_eq!(rows[0].hash, hash, "{label}"),
            None => assert!(rows[0].hash.starts_with(UNREADABLE), "{label}: {:?}", rows[0]),
        }
    }
}
