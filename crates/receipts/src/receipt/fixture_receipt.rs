use std::collections::BTreeMap;

use serde_json::json;

use super::{CheckPart, CodePart, FailingTest, LogPart, Outcome, Receipt, TestsPart, TimePart, Verdict};

pub(super) fn fixture_receipt() -> Receipt {
    Receipt {
        id: String::new(),
        check: CheckPart {
            id: "unit".into(),
            kind: "test".into(),
            level: Some("unit".into()),
            definition: json!({"command": "cargo test"}),
            definition_hash: "ab12".into(),
        },
        code: CodePart {
            before: "c0de".into(),
            after: "beef".into(),
            cover: "whole".into(),
            paths: vec!["src".into()],
            files: BTreeMap::from([("src/a.rs".to_owned(), "d1".to_owned())]),
            commit: None,
            clean: Some(true),
            sealed: false,
            outside: Vec::new(),
            ..Default::default()
        },
        platform: "linux-x86_64".into(),
        tools: BTreeMap::from([("cargo".to_owned(), "1.80.0".to_owned())]),
        machine: "m1".into(),
        outcome: Outcome { verdict: Verdict::NoTests, reason: "no tests ran".into(), exit_code: Some(0) },
        tests: TestsPart {
            passed: 0,
            failed: 1,
            skipped: 2,
            failures: vec![FailingTest { name: "t::x".into(), place: "src/a.rs:3".into(), message: "boom".into() }],
            list: "0011".into(),
            earlier_list: None,
            missing: vec!["t::gone".into()],
        },
        flaky: Vec::new(),
        selection: "all".into(),
        reach: None,
        only: None,
        time: TimePart {
            started_ms: 1000,
            wall_seconds: 1.5,
            cpu_seconds: 0.25,
            build_seconds: None,
            load: Some(2.0),
            other_load: None,
        },
        durations: None,
        log: LogPart { chars: 10, hash: "ffee".into() },
        build: None,
        signature: None,
    }
}

pub(super) const FIXTURE_TEXT: &str = concat!(
    r#"{"check":{"definition":{"command":"cargo test"},"definition_hash":"ab12","id":"unit","kind":"test","level":"unit"},"#,
    r#""code":{"after":"beef","before":"c0de","clean":true,"commit":null,"cover":"whole","files":{"src/a.rs":"d1"},"paths":["src"],"sealed":false},"#,
    r#""log":{"chars":10,"hash":"ffee"},"machine":"m1","#,
    r#""outcome":{"exit_code":0,"reason":"no tests ran","verdict":"no tests"},"platform":"linux-x86_64","selection":"all","#,
    r#""tests":{"earlier_list":null,"failed":1,"failures":[{"message":"boom","name":"t::x","place":"src/a.rs:3"}],"list":"0011","missing":["t::gone"],"passed":0,"skipped":2},"#,
    r#""time":{"build_seconds":null,"cpu_seconds":0.25,"load":2.0,"other_load":null,"started_ms":1000,"wall_seconds":1.5},"#,
    r#""tools":{"cargo":"1.80.0"}}"#,
);

pub(super) const FIXTURE_ID: &str = "547bd58662e1d24e";

pub(super) const OLD_FIXTURE_TEXT: &str = concat!(
    r#"{"check":{"definition":{"command":"cargo test"},"definition_hash":"ab12","id":"unit","kind":"test","level":"unit"},"#,
    r#""code":{"after":"beef","before":"c0de","clean":true,"commit":null,"cover":"whole","files":{"src/a.rs":"d1"},"paths":["src"],"sealed":false},"#,
    r#""log":{"chars":10,"hash":"ffee"},"machine":"m1","#,
    r#""outcome":{"exit_code":0,"reason":"no tests ran","verdict":"no tests"},"platform":"linux-x86_64","selection":"all","#,
    r#""tests":{"earlier_list":null,"failed":1,"failures":[{"message":"boom","name":"t::x","place":"src/a.rs:3"}],"list":"0011","missing":["t::gone"],"passed":0,"skipped":2},"#,
    r#""time":{"build_seconds":null,"cpu_seconds":0.25,"load":2.0,"started_ms":1000,"wall_seconds":1.5},"#,
    r#""tools":{"cargo":"1.80.0"}}"#,
);

pub(super) const OLD_FIXTURE_ID: &str = "6eaa04fe3e6e095c";
