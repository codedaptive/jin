use cjin_ting::{Reach, TestFile, TingError};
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
    assert_eq!(parse_reach(json).unwrap(), Reach {
        tests: [("y".into(), None)].into(), uncertain: [].into(), complete: true,
    });
    assert!(matches!(parse_reach("{}"), Err(TingError::Other(_))));
}
