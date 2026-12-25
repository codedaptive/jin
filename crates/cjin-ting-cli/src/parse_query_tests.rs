// codechi:test zut
use crate::parse_query::parse_query;
use cjin_ting::{Declaration, NotReady, TingError};

#[test]
fn parse_query_places_only_whole_exact_function_and_method_results() {
    let rows = [
        (
            "fewer results than limit",
            r#"{"results":[{"node":{"kind":"function","name":"testMore","qualifiedName":"testMore","filePath":"a.rs"}},{"node":{"kind":"method","name":"testMore","qualifiedName":"Suite::testMore","filePath":"b.rs"}},{"node":{"kind":"variable","name":"testMore","qualifiedName":"testMore","filePath":"c.rs"}},{"node":{"kind":"function","name":"testMoreThings","qualifiedName":"testMoreThings","filePath":"d.rs"}}]}"#,
            5,
            Ok(Ok(vec![Declaration { path: "a.rs".into(), qualified: "testMore".into() }, Declaration { path: "b.rs".into(), qualified: "Suite::testMore".into() }])),
        ),
        (
            "full page counts non-functions",
            r#"{"results":[{"node":{"kind":"function","name":"testMore","qualifiedName":"testMore","filePath":"a.rs"}},{"node":{"kind":"variable","name":"testMore","qualifiedName":"testMore","filePath":"b.rs"}}]}"#,
            2,
            Ok(Err(NotReady::CutShort("ccting query cut its answer short at 2 results for the declarations of testMore".into()))),
        ),
    ];
    let mut failures = Vec::new();
    for (name, text, limit, expected) in rows {
        if std::panic::catch_unwind(|| assert_eq!(parse_query(text, "testMore", limit), expected, "{name}")).is_err() {
            failures.push(name);
        }
    }
    if !matches!(parse_query("{", "testMore", 2), Err(TingError::Other(_))) {
        failures.push("bad JSON");
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
