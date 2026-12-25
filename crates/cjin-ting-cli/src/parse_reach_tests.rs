// codechi:test zut
use crate::parse_reach::parse_reach;
use cjin_ting::{NotReady, Note, Reach, TingError};

#[test]
fn reach_answers() {
    for (text, expected) in [
        (r#"{"affectedTests":["y"],"completeness":{"complete":true,"reasons":[]}}"#,
            Ok(Reach { tests: [("y".into(), None)].into(), ..Reach::default() })),
        (r#"{"affectedTests":["y"],"completeness":{"complete":true,"reasons":[]},"notReadInTime":null}"#,
            Ok(Reach { tests: [("y".into(), None)].into(), ..Reach::default() })),
        (r#"{"affectedTests":["a.rs","t/b.rs"],"testLevels":{"a.rs":"zut"},"uncertainTests":["t/b.rs"],"completeness":{"complete":false,"reasons":[{"kind":"unresolved","detail":"3 references"}]},"staleFiles":["src/a.rs"]}"#,
            Ok(Reach {
                tests: [("a.rs".into(), Some("zut".into())), ("t/b.rs".into(), None)].into(),
                uncertain: ["t/b.rs".into()].into(),
                complete: false,
                notes: vec![Note { kind: "unresolved".into(), detail: "3 references".into() }],
                stale: vec!["src/a.rs".into()],
            })),
        (r#"{"affectedTests":[],"completeness":{"complete":false,"reasons":[{"kind":"cut-short","detail":"cut short by depth 1"}]}}"#,
            Ok(Reach { complete: false, notes: vec![Note { kind: "cut-short".into(), detail: "cut short by depth 1".into() }], ..Reach::default() })),
        (r#"{"affectedTests":["y"],"completeness":{"complete":true,"reasons":[]},"notReadInTime":["totalDependentsTraversed"]}"#,
            Ok(Reach { tests: [("y".into(), None)].into(), ..Reach::default() })),
        (r#"{"completeness":{"complete":true,"reasons":[]}}"#,
            Err(TingError::NotReady(NotReady::Incomplete("ccting affected left out: affectedTests".into())))),
        (r#"{}"#,
            Err(TingError::NotReady(NotReady::Incomplete("ccting affected left out: affectedTests, completeness".into())))),
        (r#"{"affectedTests":[]}"#,
            Err(TingError::NotReady(NotReady::Incomplete("ccting affected left out: completeness".into())))),
        (r#"{"affectedTests":[],"completeness":{"reasons":[]}}"#,
            Err(TingError::NotReady(NotReady::Incomplete("ccting affected left out: completeness".into())))),
        (r#"{"affectedTests":["y"],"completeness":{"complete":true,"reasons":[]},"notReadInTime":["affectedTests"]}"#,
            Err(TingError::NotReady(NotReady::Incomplete("ccting affected did not read in time: affectedTests".into())))),
        (r#"{"affectedTests":["y"],"completeness":{"complete":true,"reasons":[]},"staleFiles":[],"notReadInTime":["staleFiles","totalDependentsTraversed"]}"#,
            Err(TingError::NotReady(NotReady::Incomplete("ccting affected did not read in time: staleFiles".into())))),
        (r#"{"affectedTests":["y"],"completeness":{"complete":true,"reasons":[]},"notReadInTime":["completeness"]}"#,
            Err(TingError::NotReady(NotReady::Incomplete("ccting affected did not read in time: completeness".into())))),
        (r#"{"notReadInTime":["completeness"]}"#,
            Err(TingError::NotReady(NotReady::Incomplete("ccting affected did not read in time: completeness; left out: affectedTests".into())))),
        (r#"{"affectedTests":[],"completeness":{"complete":true,"reasons":[]},"notReadInTime":"x"}"#,
            Err(TingError::NotReady(NotReady::Incomplete(r#"ccting affected gave a state Jin does not know: {"affectedTests":[],"completeness":{"complete":true,"reasons":[]},"notReadInTime":"x"}"#.into())))),
        (r#"{"basis":"graph-reachability","completeness":{"complete":false,"reasons":[{"kind":"cut-short","detail":"every try saw a write"}]}}"#,
            Err(TingError::NotReady(NotReady::CutShort("every try saw a write".into())))),
        (r#"{"message":"busy","completeness":{"complete":false,"reasons":[{"kind":"not-run","detail":"query not run: busy"}]}}"#,
            Err(TingError::NotReady(NotReady::Failed("query not run: busy".into())))),
        (r#"{"completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"pending: a.rs"}]}}"#,
            Err(TingError::NotReady(NotReady::Incomplete("ccting affected left out: affectedTests".into())))),
        ("not json",
            Err(TingError::NotReady(NotReady::PlainText("not json".into())))),
        (r#"{"affectedTests":5,"completeness":{"complete":true,"reasons":[]}}"#,
            Err(TingError::NotReady(NotReady::Incomplete(r#"ccting affected gave a state Jin does not know: {"affectedTests":5,"completeness":{"complete":true,"reasons":[]}}"#.into())))),
        (r#"{"affectedTests":[],"completeness":{"complete":"yes","reasons":[]}}"#,
            Err(TingError::NotReady(NotReady::Incomplete(r#"ccting affected gave a state Jin does not know: {"affectedTests":[],"completeness":{"complete":"yes","reasons":[]}}"#.into())))),
        (r#"{"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index","detail":"3 files unparsed"}]}}"#,
            Err(TingError::NotReady(NotReady::Incomplete("3 files unparsed".into())))),
    ] {
        assert_eq!(parse_reach(text), expected, "{text}");
    }
}
