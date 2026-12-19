// codechi:test zit
use super::fake::{config, driver, tree, Answer};
use super::*;
use cjin_ting::TingError;
use std::fs;

#[test]
fn plan_places_uses_kept_description_and_holders() {
    let mut failures = Vec::new();
    for (name, error, unknown, edited) in [
        ("ting_fails", Some(TingError::Other("placement failed".into())), false, false),
        ("ting_answers", None, false, false),
        ("unknown_module", None, true, false),
        ("edited_source", Some(TingError::Other("placement failed".into())), false, true),
    ] {
        let result = std::panic::catch_unwind(|| {
            let tmp = tempfile::tempdir().unwrap();
            let top = tmp.path().canonicalize().unwrap();
            let visible = tree(&top, &[
                ("app/Package.swift", "package\n"),
                ("app/Tests/ATests/ATests.swift", "test A\n"),
            ]);
            let described = r#"{"dependencies": [], "products": [], "targets": [
                {"c99name": "ATests", "name": "ATests", "path": "Tests/ATests", "sources": ["ATests.swift"], "type": "test"}]}"#;
            let dumped = r#"{"dependencies": [], "products": [], "targets": [
                {"name": "ATests", "type": "test", "path": "Tests/ATests", "exclude": [], "dependencies": []}]}"#;
            let (program, log) = driver(&top, &[Answer { root: "app", described: Some(described.into()), dumped: Some(dumped.into()) }],
                "ATests.ATests/testA\n", "");
            let (runner_config, jin) = config(&["app"], &program);
            let state = top.join("state");
            let evaluator = Evaluator::new(&top).excluding(state.clone());
            let ctx = Execution { config: &jin, tracked: &visible, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None };
            let ting = ting_fake::Fake::default();
            let found = Swift::new(ctx, &visible, Some(&ting), 1).list(&runner_config, "app").unwrap();
            let id = "r:app/Tests/ATests/::ATests.ATests/testA";
            assert_eq!(found.tests, [id], "{name}");
            let before = fs::read_to_string(&log).unwrap();
            if edited {
                fs::write(top.join("app/Tests/ATests/ATests.swift"), "changed test A\n").unwrap();
            }
            let answer = crate::plan_places::Answer(error.clone());
            let planning = Evaluator::new(&top).excluding(state.clone());
            let plan_ctx = Execution { evaluator: &planning, ..ctx };
            let runner = Swift::new(plan_ctx, &visible, Some(&answer), 1).planning();
            let missing = "r:app/Tests/ATests/::Ghost.Tests/testA".to_string();
            let ids = if unknown { vec![missing.clone()] } else { found.tests };
            let expected = if unknown { vec![missing] } else if edited { vec![id.to_string()] } else { vec![] };
            assert_eq!(runner.plan_places(&runner_config, "app", &ids), expected, "{name}");
            assert_eq!(runner.ting_not_ready(), if edited { None } else { error }, "{name}");
            assert_eq!(fs::read_to_string(&log).unwrap(), before, "{name}");
            if !edited {
                let case = TestCase::parse(id, &runner_config).unwrap();
                assert_eq!(runner.holder_of(&case).as_deref(), Some("app/Tests/ATests/ATests.swift"), "{name}");
            }
        });
        if result.is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
