// codechi:test zut
use cjin_ting::{Note, Reach, TestFile, TingError};
use cjin_ting_cli::{parse_reach, parse_tests};

#[test]
fn listing_preserves_words_and_nulls() {
    let json = r#"{"tests":[{"path":"x","level":"smoke"},{"path":"y","level":null}]}"#;
    assert_eq!(parse_tests(json).unwrap(), [
        TestFile { path: "x".into(), level: Some("smoke".into()) },
        TestFile { path: "y".into(), level: None },
    ]);
    assert!(matches!(parse_tests("{}"), Err(TingError::Other(_))));
}

#[test]
fn optional_reach_fields_can_be_absent() {
    let json = r#"{"affectedTests":["y"],"completeness":{"complete":true,"reasons":[]}}"#;
    assert_eq!(parse_reach(json).unwrap(), Reach { tests: [("y".into(), None)].into(), ..Reach::default() });
    assert!(matches!(parse_reach("{}"), Err(TingError::Other(_))));
}

#[test]
fn reasons_and_stale_files_are_kept_as_ting_gave_them() {
    let json = r#"{"affectedTests":["y"],"completeness":{"complete":false,"reasons":[{"kind":"unresolved","detail":"3 references"}]},
        "staleFiles":["src/a.rs"]}"#;
    let reach = parse_reach(json).unwrap();
    assert_eq!(reach.notes, [Note { kind: "unresolved".into(), detail: "3 references".into() }]);
    assert_eq!(reach.stale, ["src/a.rs"]);
    let unsettled = r#"{"basis":"graph-reachability","completeness":{"complete":false,"reasons":[{"kind":"cut-short","detail":"every try saw a write"}]}}"#;
    let reach = parse_reach(unsettled).unwrap();
    assert!(reach.tests.is_empty());
    assert_eq!(reach.stops(), ["cut-short: every try saw a write"]);
}
