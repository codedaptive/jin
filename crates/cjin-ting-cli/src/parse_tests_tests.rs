// codechi:test zut
use crate::parse_tests;
use cjin_ting::{NotReady, TestFile, TingError};

#[test]
fn listing_or_reason_for_no_answer() {
    let rows = [
        (
            r#"{"tests":[{"path":"z.rs","level":"zut","source":"declared"},{"path":"a.rs","level":null,"source":"by-path"}],"indexState":[]}"#,
            Ok(vec![
                TestFile { path: "z.rs".into(), level: Some("zut".into()) },
                TestFile { path: "a.rs".into(), level: None },
            ]),
        ),
        (
            r#"{
  "message": "The index layer for /repo/wo/a is being brought up to date over its base's new revision 4dcb5b7a, so it has no answer yet: call again shortly.",
  "indexState": [
    {
      "folder": "/repo/wo/a",
      "revision": "4dcb5b7a",
      "writes": 3
    },
    {
      "folder": "/repo",
      "revision": "4dcb5b7a",
      "writes": 12
    }
  ]
}"#,
            Err(TingError::NotReady(NotReady::Stale("The index layer for /repo/wo/a is being brought up to date over its base's new revision 4dcb5b7a, so it has no answer yet: call again shortly.".into()))),
        ),
        (
            r#"{"completeness":{"complete":false,"reasons":[{"kind":"cut-short","detail":"cut short by the index changing during all 3 reads"}]},"indexState":[]}"#,
            Err(TingError::NotReady(NotReady::CutShort("cut-short: cut short by the index changing during all 3 reads".into()))),
        ),
        (
            r#"{"completeness":{"complete":false,"reasons":[{"kind":"cut-short","detail":""},{"kind":"incomplete-index","detail":"3 files unparsed"}]}}"#,
            Err(TingError::NotReady(NotReady::CutShort("cut-short; incomplete-index: 3 files unparsed".into()))),
        ),
        (r#"{"indexState":[]}"#, Err(TingError::Other("ccting tests answered without a tests list".into()))),
    ];
    for (text, expected) in rows {
        assert_eq!(parse_tests(text), expected, "{text}");
    }
}
