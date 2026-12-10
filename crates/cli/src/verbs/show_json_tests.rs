use std::collections::BTreeMap;

use receipts::{FailingTest, Number, Receipt};
use serde_json::json;

use super::show_fixture::show_fixture;
use super::show_json;
use crate::json::{json_text, JsonValue};

/// One row: its name, the receipt, whether it is shared, its numbers, the expected JSON.
type Row<'a> = (&'a str, Receipt, bool, &'a [Number], &'a str);

/// The fixture's failed receipt, its first failing test renamed to the short name and place this test's literal
/// carries, with one flaky test.
fn failed() -> Receipt {
    let mut r = show_fixture(false);
    r.tests.failures[0].name = "t_range".into();
    r.tests.failures[0].place = "search/t.py:57".into();
    r.flaky = vec![FailingTest { name: "t_flap".into(), place: "search/f.rs:3".into(), message: "timed out".into() }];
    r
}

#[test]
fn show_json_writes_the_facts_as_members_in_order() {
    let mut measure = show_fixture(true);
    measure.check.kind = "measure".into();
    let numbers = vec![
        Number { name: "speed".into(), value: 100.0, unit: "ops".into() },
        Number { name: "ratio".into(), value: 1.5, unit: String::new() },
    ];
    let mut takes_in = show_fixture(true);
    takes_in.check.definition =
        json!({"run": "cargo test", "runner": "cargo", "also": ["../lab/", "../shared/"], "starts": "scripts/run.sh"});
    takes_in.code.files =
        BTreeMap::from([("Cargo.lock".to_owned(), "d1".to_owned()), ("src/lib.rs".to_owned(), "d2".to_owned())]);
    let rows: Vec<Row> = vec![
        (
            "shared failed receipt",
            failed(),
            true,
            &[],
            concat!(
                r#"{"receipt":"8b21d04c7e11a3f2","shared":true,"#,
                r#""check":{"id":"search-unit","kind":"test","level":"unit"},"#,
                r#""verdict":"failed","reason":"2 tests failed","exit_code":101,"#,
                r#""code":{"before":"c0de","after":"c0de","commit":"abc123","clean":true,"sealed":false,"#,
                r#""cover":"declared","paths":["search/","Cargo.lock"],"also":[],"starts":null,"pins":[]},"#,
                r#""command":["cargo","test"],"platform":"macos-arm64","machine":"m-1a2b","#,
                r#""tools":{"cargo":"1.80.0","rustc":"1.80.0"},"#,
                r#""tests":{"passed":86,"failed":2,"skipped":0,"failures":["#,
                r#"{"name":"t_range","place":"search/t.py:57","message":"assert 3 == 4"},"#,
                r#"{"name":"t_quiet","place":"search/lib.rs:9","message":""}],"#,
                r#""flaky":[{"name":"t_flap","place":"search/f.rs:3","message":"timed out"}],"#,
                r#""gone":["t_old","t_older"]},"numbers":[],"#,
                r#""log":{"chars":5120}}"#,
            ),
        ),
        (
            "store-only proven receipt, code moved",
            show_fixture(true),
            false,
            &[],
            concat!(
                r#"{"receipt":"0123456789abcdef","shared":false,"#,
                r#""check":{"id":"search-unit","kind":"test","level":null},"#,
                r#""verdict":"proven","reason":"","exit_code":null,"#,
                r#""code":{"before":"c0de","after":"beef","commit":null,"clean":null,"sealed":true,"#,
                r#""cover":"whole","paths":[],"also":[],"starts":null,"pins":[]},"#,
                r#""command":null,"platform":"macos-arm64","machine":"m-1a2b","tools":{},"#,
                r#""tests":{"passed":3,"failed":0,"skipped":1,"failures":[],"flaky":[],"gone":[]},"numbers":[],"#,
                r#""log":{"chars":0}}"#,
            ),
        ),
        (
            "measure receipt with its numbers after the tests, before the log",
            measure,
            false,
            &numbers,
            concat!(
                r#"{"receipt":"0123456789abcdef","shared":false,"#,
                r#""check":{"id":"search-unit","kind":"measure","level":null},"#,
                r#""verdict":"proven","reason":"","exit_code":null,"#,
                r#""code":{"before":"c0de","after":"beef","commit":null,"clean":null,"sealed":true,"#,
                r#""cover":"whole","paths":[],"also":[],"starts":null,"pins":[]},"#,
                r#""command":null,"platform":"macos-arm64","machine":"m-1a2b","tools":{},"#,
                r#""tests":{"failures":[],"flaky":[],"gone":[]},"#,
                r#""numbers":[{"name":"speed","value":100,"unit":"ops"},{"name":"ratio","value":1.5,"unit":""}],"#,
                r#""log":{"chars":0}}"#,
            ),
        ),
        (
            "also, starts and pins in the code object",
            takes_in,
            false,
            &[],
            concat!(
                r#"{"receipt":"0123456789abcdef","shared":false,"#,
                r#""check":{"id":"search-unit","kind":"test","level":null},"#,
                r#""verdict":"proven","reason":"","exit_code":null,"#,
                r#""code":{"before":"c0de","after":"beef","commit":null,"clean":null,"sealed":true,"#,
                r#""cover":"whole","paths":[],"also":["../lab/","../shared/"],"starts":"scripts/run.sh","#,
                r#""pins":["Cargo.lock"]},"#,
                r#""command":null,"platform":"macos-arm64","machine":"m-1a2b","tools":{},"#,
                r#""tests":{"passed":3,"failed":0,"skipped":1,"failures":[],"flaky":[],"gone":[]},"numbers":[],"#,
                r#""log":{"chars":0}}"#,
            ),
        ),
    ];
    for (name, receipt, shared, numbers, expected) in rows {
        assert_eq!(json_text(&JsonValue::Obj(show_json(&receipt, shared, numbers))), expected, "row: {name}");
    }
    let mut command = show_fixture(true);
    command.check.kind = "command".into();
    command.tests.passed = 0;
    command.tests.skipped = 0;
    let members = show_json(&command, false, &[]);
    let tests = &members.iter().find(|(key, _)| key == "tests").unwrap().1;
    assert_eq!(json_text(tests), r#"{"not_counted":true,"failures":[],"flaky":[],"gone":[]}"#, "command");
}
