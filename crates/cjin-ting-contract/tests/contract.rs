// codechi:test zit
use cjin_ting::{Declaration, NotReady, NotYetWhy, Note, Passage, Reach, TestFile, TestListing, Ting, TingError};
use cjin_ting_cli::CliTing;
#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
#[cfg(unix)]
use std::path::Path;
use ting_fake::{Fake, Unready, WithStale};
use std::time::{Duration, Instant};

#[cfg(unix)]
fn script(top: &Path, body: &str) -> CliTing {
    let path = top.join("ccting");
    fs::write(&path, format!("#!/bin/sh\nset -eu\n{body}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
    CliTing::new(path, top)
}

#[cfg(unix)]
const ANSWERS: &str = r#"
top=${0%/*}
case "$*" in
    "status --json $top") echo '{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}' ;;
    --version) echo '1.0.1 (x)' ;;
    "tests --json -p $top")
        echo '{"tests":[{"path":"a.rs","level":"zut","source":"declared"},{"path":"tests/b.rs","level":null,"source":"by-path"}],"indexState":{}}' ;;
    "affected --json --depth 2147483647 -p $top --stdin")
        files=$(cat)
        if [ "$files" = unknown ]; then
            echo '{"affectedTests":[],"completeness":{"complete":true,"reasons":[]}}'
            exit 0
        fi
        [ "$files" = "src/x.rs
src/y.rs" ]
        echo '{"changedFiles":["src/x.rs","src/y.rs"],"affectedTests":["a.rs","tests/b.rs"],"testLevels":{"a.rs":"zut"},"uncertainTests":["tests/b.rs"],"totalDependentsTraversed":2,"basis":"graph-reachability","completeness":{"complete":false,"reasons":[{"kind":"name-only"},{"kind":"stale","detail":"1 file changed"}]},"indexState":{},"staleFiles":["src/x.rs"]}' ;;
    "query testMore --json --limit 500 -p $top")
        echo '{"results":[{"node":{"kind":"method","name":"testMore","qualifiedName":"PriceTests::testMore","filePath":"T/More.swift"},"score":9},{"node":{"kind":"method","name":"testMoreThings","qualifiedName":"A::testMoreThings","filePath":"T/A.swift"},"score":3},{"node":{"kind":"variable","name":"testMore","qualifiedName":"testMore","filePath":"T/B.swift"},"score":1}],"indexState":[]}' ;;
    *) exit 2 ;;
esac
"#;

fn notes() -> Vec<Note> {
    vec![Note { kind: "name-only".into(), detail: "".into() }, Note { kind: "stale".into(), detail: "1 file changed".into() }]
}

fn check(ting: &dyn Ting) {
    assert_eq!(ting.ready(), Ok(()));
    assert_eq!(ting.test_files().unwrap(), [
        TestFile { path: "a.rs".into(), level: Some("zut".into()) },
        TestFile { path: "tests/b.rs".into(), level: None },
    ]);
    assert_eq!(ting.test_listing().unwrap(), TestListing {
        files: vec![
            TestFile { path: "a.rs".into(), level: Some("zut".into()) },
            TestFile { path: "tests/b.rs".into(), level: None },
        ],
        stale: vec![],
    });
    assert_eq!(ting.reach(&["src/x.rs".into(), "src/y.rs".into()]).unwrap(), Reach {
        tests: [("a.rs".into(), Some("zut".into())), ("tests/b.rs".into(), None)].into(),
        uncertain: ["tests/b.rs".into()].into(),
        complete: false,
        notes: notes(),
        stale: vec!["src/x.rs".into()],
    });
    for changes in [vec![], vec!["unknown".into()]] {
        assert_eq!(ting.reach(&changes).unwrap(), Reach::default());
    }
    assert_eq!(ting.passage("a.rs", &["src".into()]).unwrap(), Passage::CannotSay);
    assert_eq!(ting.declared("testMore").unwrap(), [Declaration { path: "T/More.swift".into(), qualified: "PriceTests::testMore".into() }]);
}

#[test]
fn both_answer_the_same_questions() {
    #[cfg(unix)]
    {
        let dir = tempfile::tempdir().unwrap();
        check(&script(dir.path(), ANSWERS));
    }
    let fake = Fake {
        files: vec![
            TestFile { path: "a.rs".into(), level: Some("zut".into()) },
            TestFile { path: "tests/b.rs".into(), level: None },
        ],
        reaches: [
            ("src/x.rs".into(), Reach {
                tests: [("tests/b.rs".into(), None), ("a.rs".into(), Some("zut".into()))].into(),
                uncertain: ["a.rs".into(), "tests/b.rs".into()].into(),
                complete: false,
                notes: notes(),
                stale: vec!["src/x.rs".into()],
            }),
            ("src/y.rs".into(), Reach {
                tests: [("a.rs".into(), Some("zut".into()))].into(),
                ..Reach::default()
            }),
        ].into(),
        passages: [(("a.rs".into(), vec!["other".into()]), Passage::Around)].into(),
        declarations: [("testMore".into(), vec![Declaration { path: "T/More.swift".into(), qualified: "PriceTests::testMore".into() }])].into(),
    };
    check(&fake);
    assert_eq!(fake.passage("a.rs", &["other".into()]).unwrap(), Passage::Around);
}

#[test]
fn test_listing_hands_stale_files_up_without_changing_test_files() {
    #[cfg(unix)]
    let dir = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    let cli = script(dir.path(), r#"if [ "$1" = --version ]; then echo '1.1.3 (10571c1c91ba)'; else echo '{"tests":[{"path":"a.rs","level":"zut"}],"staleFiles":["tests/gone.rs"],"indexState":[]}' ; fi"#);
    let expected = TestListing {
        files: vec![TestFile { path: "a.rs".into(), level: Some("zut".into()) }],
        stale: vec!["tests/gone.rs".into()],
    };
    let fake = WithStale {
        fake: Fake {
            files: expected.files.clone(),
            reaches: [].into(),
            passages: [].into(),
            declarations: [].into(),
        },
        stale: expected.stale.clone(),
    };
    #[cfg(unix)]
    assert_eq!(cli.test_listing(), Ok(expected.clone()));
    assert_eq!(fake.test_listing(), Ok(expected.clone()));
    #[cfg(unix)]
    assert_eq!(cli.test_files(), Ok(expected.files.clone()));
    assert_eq!(fake.test_files(), Ok(expected.files.clone()));
    #[cfg(unix)]
    let stale_dir = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    let stale_cli = script(stale_dir.path(), r#"if [ "$1" = --version ]; then echo '1.1.3 (10571c1c91ba)'; else echo '{"tests":[{"path":"a.rs","level":"zut"}],"completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"1 file differs on disk from the index: tests/gone.rs"}]},"indexState":[]}' ; fi"#);
    #[cfg(unix)]
    assert_eq!(stale_cli.test_listing(), Ok(TestListing {
        files: vec![TestFile { path: "a.rs".into(), level: Some("zut".into()) }],
        stale: vec!["tests/gone.rs".into()],
    }));
    #[cfg(unix)]
    assert_eq!(stale_cli.test_files(), Err(TingError::NotReady(NotReady::Incomplete("stale: 1 file differs on disk from the index: tests/gone.rs".into()))));
    let reason = NotReady::Incomplete("partial".into());
    let unready = Unready { reason: reason.clone() };
    assert_eq!(unready.test_listing(), Err(TingError::NotReady(reason)));
}

#[test]
fn default_fake_is_ready() {
    assert_eq!(Fake::default().ready(), Ok(()));
}

#[test]
fn readiness_and_later_questions_report_not_ready() {
    let rows = [
        ("missing", "", NotReady::Missing, "missing"),
        ("old-status", r#"echo '{"initialized":true,"version":"1.0.0","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete"}}'"#, NotReady::TooOld("1.0.0".into()), "ready"),
        ("old-question", r#"echo '1.0.0 (x)'"#, NotReady::TooOld("1.0.0".into()), "tests"),
        ("silent-status", "exec sleep 30", NotReady::Silent(3), "ready"),
        ("no-index-status", r#"echo '{"initialized":false,"version":"1.1.2","lastIndexed":null}'"#, NotReady::NoIndex, "ready"),
        ("no-index-question", r#"if [ "$1" = --version ]; then echo '1.1.2 (x)'; else echo "Ting not initialized in ${0%/*}" >&2; exit 1; fi"#, NotReady::NoIndex, "tests"),
        ("incomplete", r#"echo '{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete"},"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index","detail":"3 files unparsed"}]}}'"#, NotReady::Incomplete("incomplete-index: 3 files unparsed".into()), "ready"),
        ("partial-1.1.4", r#"echo '{"initialized":true,"version":"1.1.4","projectPath":"/o/wo/a","indexPath":"/o/wo/a/.ccting","lastIndexed":"2026-12-19T04:16:09.415Z","pendingChanges":{"added":0,"modified":0,"removed":0},"worktreeMismatch":null,"rebuildInProgress":false,"index":{"builtWithVersion":"0.2.0","builtWithExtractionVersion":28,"currentExtractionVersion":28,"state":"complete"},"notReadInTime":["reindexRecommended","frameworksChangedSinceIndex","filesNeedingReindex","filesWithParseErrors"]}'"#, NotReady::Incomplete("ccting status did not read in time: reindexRecommended, filesNeedingReindex".into()), "ready"),
        ("late-files-needing-reindex", r#"echo '{"initialized":true,"version":"1.1.4","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false},"notReadInTime":["filesNeedingReindex"]}'"#, NotReady::Incomplete("ccting status did not read in time: filesNeedingReindex".into()), "ready"),
        ("stale", r#"echo '{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":2,"removed":0},"rebuildInProgress":false,"index":{"state":"complete"}}'"#, NotReady::Stale("pending changes: 0 added, 2 modified, 0 removed".into()), "ready"),
        ("building", r#"echo '{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":true,"index":{"state":"complete"}}'"#, NotReady::NotYet(NotYetWhy::Building), "ready"),
        ("queued", r#"printf '{"indexBuild":"queued","root":"%s","queuePlace":3}\n' "${0%/*}"; exit 75"#, NotReady::NotYet(NotYetWhy::Queued(3)), "declared"),
        ("plain", r#"if [ "$1" = --version ]; then echo '1.1.2 (x)'; else echo hello; fi"#, NotReady::PlainText("hello".into()), "tests"),
        (
            "stale-layer",
            r#"if [ "$1" = --version ]; then echo '1.1.3 (10571c1c91ba)'; exit 0; fi
cat <<'JSON'
{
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
}
JSON"#,
            NotReady::Stale("The index layer for /repo/wo/a is being brought up to date over its base's new revision 4dcb5b7a, so it has no answer yet: call again shortly.".into()),
            "tests",
        ),
        (
            "incomplete-listing",
            r#"if [ "$1" = --version ]; then echo '1.1.3 (10571c1c91ba)'; exit 0; fi
cat <<'JSON'
{"tests":[{"path":"a.rs","level":"zut","source":"declared"}],"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index","detail":"the index's last build or sync did not finish"}]},"indexState":[]}
JSON"#,
            NotReady::Incomplete("incomplete-index: the index's last build or sync did not finish".into()),
            "tests",
        ),
        ("silent-question", "exec sleep 30", NotReady::Silent(3), "declared"),
    ];
    for (name, _body, reason, question) in rows {
        let dir = tempfile::tempdir().unwrap();
        #[cfg(unix)]
        let cli = if question == "missing" { CliTing::new(dir.path().join("absent"), dir.path()) } else { script(dir.path(), _body) };
        #[cfg(unix)]
        let cli = if matches!(reason, NotReady::Silent(_)) {
            cli.with_ready_bound(Duration::from_secs(3)).with_question_bound(Duration::from_secs(3))
        } else if name == "incomplete-listing" {
            cli.with_question_bound(Duration::from_secs(3))
        } else {
            cli
        };
        let fake = Unready { reason: reason.clone() };
        assert_eq!(fake.ready(), Err(reason.clone()), "{name}");
        match question {
            "ready" => {
                #[cfg(unix)]
                assert_eq!(cli.ready(), Err(reason.clone()), "{name}");
            }
            "missing" => {
                #[cfg(not(unix))]
                let cli = CliTing::new(dir.path().join("absent"), dir.path());
                assert_eq!(cli.ready(), Err(reason.clone()), "{name}");
                assert_eq!(cli.reach(&[]).unwrap(), Reach::default());
                assert_eq!(cli.passage("x", &[]).unwrap(), Passage::CannotSay);
                let error = cli.test_files().unwrap_err();
                assert_eq!(error, TingError::NotReady(reason.clone()));
                for token in ["ccting", "PATH", "CJIN_CCTING"] { assert!(error.to_string().contains(token)); }
                assert_eq!(fake.test_files(), Err(TingError::NotReady(reason.clone())));
            }
            "tests" => {
                #[cfg(unix)]
                let error = cli.test_files().unwrap_err();
                #[cfg(unix)]
                assert_eq!(error, TingError::NotReady(reason.clone()), "{name}");
                assert_eq!(fake.test_files(), Err(TingError::NotReady(reason.clone())), "{name}");
                #[cfg(unix)]
                if name == "old-question" { assert!(error.to_string().contains("1.0.1")); }
                if name == "no-index-question" {
                    #[cfg(unix)]
                    assert!(error.to_string().contains("ccting init"));
                    #[cfg(unix)]
                    assert_eq!(cli.reach(&["x".into()]), Err(TingError::NotReady(NotReady::NoIndex)));
                    assert_eq!(fake.reach(&["x".into()]), Err(TingError::NotReady(NotReady::NoIndex)));
                }
            }
            "declared" => {
                #[cfg(unix)]
                let error = cli.declared("x").unwrap_err();
                #[cfg(unix)]
                assert_eq!(error, TingError::NotReady(reason.clone()), "{name}");
                assert_eq!(fake.declared("x"), Err(TingError::NotReady(reason.clone())), "{name}");
                #[cfg(unix)]
                assert!(!error.to_string().contains("was stopped at the bound"));
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn later_failures_and_cut_short_are_not_ready() {
    for (_body, cut_short) in [
        #[cfg(unix)]
        ("echo boom >&2; exit 1", false),
        (r#"echo '{"groups":[],"truncated":{"hits":1}}'"#, true),
    ] {
        #[cfg(unix)]
        let dir = tempfile::tempdir().unwrap();
        #[cfg(unix)]
        let cli = script(dir.path(), _body);
        if cut_short {
            let end = Instant::now() + Duration::from_secs(3600);
            #[cfg(unix)]
            let mut failures = Vec::new();
            for row in [
                ("declarations", #[cfg(unix)] cli.declared_all(&["x".into()], "", end).map(|_| ())),
                ("mentions", #[cfg(unix)] cli.mentioned_all(&["x".into()], "", end).map(|_| ())),
            ] {
                let kind = row.0;
                #[cfg(unix)]
                let actual = row.1;
                let reason = NotReady::CutShort(format!("ccting grep cut its answer short at ccting for the {kind} of x"));
                let fake = Unready { reason: reason.clone() };
                assert_eq!(fake.ready(), Err(reason.clone()));
                let fake_answer = if kind == "declarations" {
                    fake.declared_all(&["x".into()], "", end).map(|_| ())
                } else {
                    fake.mentioned_all(&["x".into()], "", end).map(|_| ())
                };
                assert_eq!(fake_answer, Err(TingError::NotReady(reason.clone())));
                #[cfg(unix)]
                if std::panic::catch_unwind(|| assert_eq!(actual, Err(TingError::NotReady(reason)), "{kind}")).is_err() {
                    failures.push(kind);
                }
            }
            #[cfg(unix)]
            assert!(failures.is_empty(), "failed rows: {failures:?}");
        } else {
            #[cfg(unix)]
            {
                let reason = match cli.declared("x").unwrap_err() {
                    TingError::NotReady(NotReady::Failed(s)) if s.contains("boom") => NotReady::Failed(s),
                    other => panic!("unexpected error: {other:?}"),
                };
                let fake = Unready { reason: reason.clone() };
                assert_eq!(fake.ready(), Err(reason.clone()));
                assert_eq!(fake.declared("x"), Err(TingError::NotReady(reason)));
            }
        }
    }
}

#[test]
fn only_an_incomplete_stale_cut_short_or_unrun_answer_stops() {
    let note = |kind: &str| Note { kind: kind.into(), detail: format!("{kind} detail") };
    for kind in ["incomplete-index", "stale", "cut-short", "not-run"] {
        assert!(note(kind).stops(), "{kind}");
    }
    for kind in ["unresolved", "name-only", "dynamic", "not-indexed"] {
        assert!(!note(kind).stops(), "{kind}");
    }
    let reach = Reach { notes: vec![note("unresolved"), note("cut-short")], stale: vec!["a.rs".into()], ..Reach::default() };
    assert_eq!(reach.stops(), ["cut-short: cut-short detail", "stale: a.rs"]);
    assert_eq!(reach.remarks(), ["unresolved: unresolved detail"]);
}
