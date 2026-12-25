// codechi:test zut
use crate::parse_tests;
use cjin_ting::{NotReady, TestFile, TestListing, TingError};

#[test]
fn listing_or_reason_for_no_answer() {
    let rows = [
        (
            r#"{"tests":[{"path":"z.rs","level":"zut","source":"declared"},{"path":"a.rs","level":null,"source":"by-path"}],"indexState":[]}"#,
            Ok((TestListing {
                files: vec![
                    TestFile { path: "z.rs".into(), level: Some("zut".into()) },
                    TestFile { path: "a.rs".into(), level: None },
                ],
                stale: vec![],
            }, None)),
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
        (
            r#"{"tests":[{"path":"a.rs","level":"zut"}],"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index","detail":"the index's last build or sync did not finish"}]}}"#,
            Err(TingError::NotReady(NotReady::Incomplete("incomplete-index: the index's last build or sync did not finish".into()))),
        ),
        (
            r#"{"tests":[{"path":"a.rs"}],"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index"},{"kind":"cut-short","detail":"index changed"}]}}"#,
            Err(TingError::NotReady(NotReady::CutShort("incomplete-index; cut-short: index changed".into()))),
        ),
        (
            r#"{"tests":[{"path":"a.rs","level":"zut"}],"completeness":{"complete":true,"reasons":[]}}"#,
            Ok((TestListing {
                files: vec![TestFile { path: "a.rs".into(), level: Some("zut".into()) }],
                stale: vec![],
            }, None)),
        ),
        (
            r#"{"tests":[],"completeness":{"complete":true,"reasons":[{"kind":"cut-short"}]}}"#,
            Ok((TestListing { files: vec![], stale: vec![] }, None)),
        ),
        (
            r#"{"completeness":{"complete":false,"reasons":[]}}"#,
            Err(TingError::NotReady(NotReady::Incomplete("complete: false".into()))),
        ),
        (
            r#"{"completeness":{"reasons":[{"kind":"incomplete-index"}]}}"#,
            Err(TingError::NotReady(NotReady::Incomplete("incomplete-index".into()))),
        ),
        (
            r#"{"tests":[{"path":"a.rs","level":"zut"}],"staleFiles":["tests/gone.rs"],"indexState":[]}"#,
            Ok((TestListing {
                files: vec![TestFile { path: "a.rs".into(), level: Some("zut".into()) }],
                stale: vec!["tests/gone.rs".into()],
            }, None)),
        ),
        (
            r#"{"tests":[{"path":"a.rs","level":"zut"}],"completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"1 file differs on disk from the index: tests/gone.rs"}]}}"#,
            Ok((TestListing {
                files: vec![TestFile { path: "a.rs".into(), level: Some("zut".into()) }],
                stale: vec!["tests/gone.rs".into()],
            }, Some(NotReady::Incomplete("stale: 1 file differs on disk from the index: tests/gone.rs".into())))),
        ),
        (
            r#"{"tests":[{"path":"a.rs","level":"zut"}],"completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"2 files differ on disk from the index"}]}}"#,
            Err(TingError::NotReady(NotReady::Incomplete("stale: 2 files differ on disk from the index".into()))),
        ),
        (
            r#"{"tests":[{"path":"a.rs","level":"zut"}],"completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"1 file differs on disk from the index: tests/gone.rs"},{"kind":"incomplete-index","detail":"the index's last build or sync did not finish"}]}}"#,
            Err(TingError::NotReady(NotReady::Incomplete("stale: 1 file differs on disk from the index: tests/gone.rs; incomplete-index: the index's last build or sync did not finish".into()))),
        ),
        (
            r#"{"tests":[{"path":"a.rs","level":"zut"}],"staleFiles":["tests/gone.rs","tests/other.rs"],"completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"2 files differ on disk from the index: tests/other.rs, tests/new.rs"}]}}"#,
            Ok((TestListing {
                files: vec![TestFile { path: "a.rs".into(), level: Some("zut".into()) }],
                stale: vec!["tests/gone.rs".into(), "tests/other.rs".into(), "tests/new.rs".into()],
            }, Some(NotReady::Incomplete("stale: 2 files differ on disk from the index: tests/other.rs, tests/new.rs".into())))),
        ),
        (
            r#"{"completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"1 file differs on disk from the index: tests/gone.rs"}]}}"#,
            Err(TingError::NotReady(NotReady::Incomplete("stale: 1 file differs on disk from the index: tests/gone.rs".into()))),
        ),
        (r#"{"indexState":[]}"#, Err(TingError::Other("ccting tests answered without a tests list".into()))),
    ];
    for (text, expected) in rows {
        assert_eq!(parse_tests(text, &std::collections::BTreeSet::new()), expected, "{text}");
    }
}
