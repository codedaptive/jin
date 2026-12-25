// codechi:test zit
use cjin_ting::{Declaration, NotReady, NotYetWhy, Note, Passage, Reach, TestFile, TestListing, Ting, TingError};
use cjin_ting_cli::CliTing;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use ting_fake::{Fake, Unready, WithStale};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[cfg(unix)]
fn script(top: &Path, body: &str) -> CliTing {
    let path = top.join("ccting");
    fs::write(&path, format!("#!/bin/sh\nset -eu\n{body}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
    CliTing::new(path, top)
}

#[cfg(windows)]
fn script(top: &Path, body: &str) -> CliTing {
    let path = top.join("ccting.cmd");
    fs::write(&path, "@echo off\r\npowershell -NoProfile -NonInteractive -ExecutionPolicy Bypass -File \"%~dp0ting.ps1\" %*\r\nexit /b %errorlevel%\r\n").unwrap();
    let literal = top.to_str().unwrap().replace('\'', "''");
    fs::write(top.join("ting.ps1"), format!("\u{feff}$top = '{literal}'\n[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)\n{body}\n")).unwrap();
    CliTing::new(path, top)
}

#[cfg(windows)]
const ANSWERS: &str = r#"
$command = $args -join ' '
if ($command -ceq "status --json $top") {
    [Console]::Out.Write('{"initialized":true,"version":"1.1.2","projectPath":"' + $top.Replace('\','\\') + '","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}' + "`n")
} elseif ($command -ceq '--version') {
    [Console]::Out.Write("1.0.1 (x)`n")
} elseif ($command -ceq "tests --json -p $top") {
    [Console]::Out.Write('{"tests":[{"path":"a.rs","level":"zut","source":"declared"},{"path":"tests/b.rs","level":null,"source":"by-path"}],"indexState":{}}' + "`n")
} elseif ($command -ceq "affected --json --depth 2147483647 -p $top --stdin") {
    $files = @([Console]::In.ReadToEnd() -split '\r?\n' | Where-Object { $_ -ne '' })
    if ($files.Count -eq 1 -and $files[0] -ceq 'unknown') {
        [Console]::Out.Write('{"affectedTests":[],"completeness":{"complete":true,"reasons":[]}}' + "`n")
        exit 0
    }
    if ($files.Count -ne 2 -or $files[0] -cne 'src/x.rs' -or $files[1] -cne 'src/y.rs') { exit 1 }
    [Console]::Out.Write('{"changedFiles":["src/x.rs","src/y.rs"],"affectedTests":["a.rs","tests/b.rs"],"testLevels":{"a.rs":"zut"},"uncertainTests":["tests/b.rs"],"totalDependentsTraversed":2,"basis":"graph-reachability","completeness":{"complete":false,"reasons":[{"kind":"name-only"},{"kind":"stale","detail":"1 file changed"}]},"indexState":{},"staleFiles":["src/x.rs"]}' + "`n")
} elseif ($command -ceq "query testMore --json --limit 500 -p $top") {
    [Console]::Out.Write('{"results":[{"node":{"kind":"method","name":"testMore","qualifiedName":"PriceTests::testMore","filePath":"T/More.swift"},"score":9},{"node":{"kind":"method","name":"testMoreThings","qualifiedName":"A::testMoreThings","filePath":"T/A.swift"},"score":3},{"node":{"kind":"variable","name":"testMore","qualifiedName":"testMore","filePath":"T/B.swift"},"score":1}],"indexState":[]}' + "`n")
} else { exit 2 }
"#;

#[cfg(unix)]
const ANSWERS: &str = r#"
top=${0%/*}
case "$*" in
    "status --json $top") printf '{"initialized":true,"version":"1.1.2","projectPath":"%s","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}\n' "$top" ;;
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
    assert_eq!(ting.test_files(&std::collections::BTreeSet::new()).unwrap(), [
        TestFile { path: "a.rs".into(), level: Some("zut".into()) },
        TestFile { path: "tests/b.rs".into(), level: None },
    ]);
    assert_eq!(ting.test_listing(&std::collections::BTreeSet::new()).unwrap(), TestListing {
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
    assert_eq!(ting.declared("testMore"), Ok(Ok(vec![Declaration { path: "T/More.swift".into(), qualified: "PriceTests::testMore".into() }])));
}

macro_rules! answer {
    ($text:literal) => {{
        #[cfg(unix)]
        { concat!("echo '", $text, "'") }
        #[cfg(windows)]
        { concat!("[Console]::Out.Write('", $text, "' + \"`n\")") }
    }};
    ($before:literal, $after:literal) => {{
        #[cfg(unix)]
        { concat!("echo '", $before, r#"'"${0%/*}"'"#, $after, "'") }
        #[cfg(windows)]
        { concat!("[Console]::Out.Write('", $before, r#"' + $top.Replace('\','\\') + '"#, $after, "' + \"`n\")") }
    }};
}

macro_rules! listing {
    ($json:literal) => {{
        #[cfg(unix)]
        { concat!(r#"if [ "$1" = --version ]; then echo '1.1.3 (10571c1c91ba)'; exit 0; fi
cat <<'JSON'
"#, $json, "\nJSON") }
        #[cfg(windows)]
        { concat!(r#"if ($args[0] -eq '--version') { [Console]::Out.Write("1.1.3 (10571c1c91ba)`n"); exit 0 }
$json = @'
"#, $json, r#"
'@
[Console]::Out.Write($json.Replace("`r`n", "`n") + "`n")"#) }
    }};
}

#[test]
fn both_answer_the_same_questions() {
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
        cut_short: [].into(),
    };
    check(&fake);
    assert_eq!(fake.passage("a.rs", &["other".into()]).unwrap(), Passage::Around);
}

#[test]
fn test_listing_hands_stale_files_up_without_changing_test_files() {
    let dir = tempfile::tempdir().unwrap();
    let cli = script(dir.path(), listing!(r#"{"tests":[{"path":"a.rs","level":"zut"}],"staleFiles":["tests/gone.rs"],"indexState":[]}"#));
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
            cut_short: [].into(),
        },
        stale: expected.stale.clone(),
    };
    assert_eq!(cli.test_listing(&std::collections::BTreeSet::new()), Ok(expected.clone()));
    assert_eq!(fake.test_listing(&std::collections::BTreeSet::new()), Ok(expected.clone()));
    assert_eq!(cli.test_files(&std::collections::BTreeSet::new()), Ok(expected.files.clone()));
    assert_eq!(fake.test_files(&std::collections::BTreeSet::new()), Ok(expected.files.clone()));
    let stale_dir = tempfile::tempdir().unwrap();
    let stale_cli = script(stale_dir.path(), listing!(r#"{"tests":[{"path":"a.rs","level":"zut"}],"completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"1 file differs on disk from the index: tests/gone.rs"}]},"indexState":[]}"#));
    assert_eq!(stale_cli.test_listing(&std::collections::BTreeSet::new()), Ok(TestListing {
        files: vec![TestFile { path: "a.rs".into(), level: Some("zut".into()) }],
        stale: vec!["tests/gone.rs".into()],
    }));
    assert_eq!(stale_cli.test_files(&std::collections::BTreeSet::new()), Err(TingError::NotReady(NotReady::Incomplete("stale: 1 file differs on disk from the index: tests/gone.rs".into()))));
    let reason = NotReady::Incomplete("partial".into());
    let unready = Unready { reason: reason.clone() };
    assert_eq!(unready.test_listing(&std::collections::BTreeSet::new()), Err(TingError::NotReady(reason)));
}

#[test]
fn check_fresh_with_a_past_deadline_does_not_ask_checkpoint() {
    let dir = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    let body = r#"
case "$1" in
  checkpoint) touch "${0%/*}/checkpoint-asked" ;;
  sync) touch "${0%/*}/synced" ;;
esac
exit 9
"#;
    #[cfg(windows)]
    let body = r#"
if ($args[0] -eq 'checkpoint') { [IO.File]::WriteAllText("$top\checkpoint-asked", '') }
if ($args[0] -eq 'sync') { [IO.File]::WriteAllText("$top\synced", '') }
exit 9
"#;
    let cli = script(dir.path(), body).with_catch_up(Duration::from_secs(30));
    let answer = cli.check_fresh(Instant::now() - Duration::from_secs(1), &std::collections::BTreeSet::new());
    assert_eq!(answer, Err(TingError::Other("stale: not asked: the call's deadline had passed".into())));
    assert!(!dir.path().join("checkpoint-asked").exists());
    assert!(!dir.path().join("synced").exists());
    let fake = Fake::default();
    let with_stale = WithStale { fake: Fake::default(), stale: vec!["src/a.rs".into()] };
    for (name, ting) in [("fake", &fake as &dyn Ting), ("with_stale", &with_stale as &dyn Ting)] {
        assert_eq!(ting.check_fresh(Instant::now() - Duration::from_secs(1), &std::collections::BTreeSet::new()), Ok(()), "{name}");
    }
}

#[test]
fn default_fake_is_ready() {
    assert_eq!(Fake::default().ready(), Ok(()));
}

#[test]
fn readiness_and_later_questions_report_not_ready() {
    #[cfg(unix)]
    const NO_INDEX: &str = r#"if [ "$1" = --version ]; then echo '1.1.2 (x)'; else echo "Ting not initialized in ${0%/*}" >&2; exit 1; fi"#;
    #[cfg(windows)]
    const NO_INDEX: &str = r#"
if ($args[0] -eq '--version') { [Console]::Out.Write("1.1.2 (x)`n"); exit 0 }
if ($args[0] -eq 'affected') { $null = [Console]::In.ReadToEnd() }
[Console]::Error.Write("Ting not initialized in $top`n")
exit 1"#;
    #[cfg(unix)]
    const PLAIN: &str = r#"if [ "$1" = --version ]; then echo '1.1.2 (x)'; else echo hello; fi"#;
    #[cfg(windows)]
    const PLAIN: &str = r#"if ($args[0] -eq '--version') { [Console]::Out.Write("1.1.2 (x)`n") } else { [Console]::Out.Write("hello`n") }"#;
    #[cfg(unix)]
    const QUEUED: &str = r#"printf '{"indexBuild":"queued","root":"%s","queuePlace":3}\n' "${0%/*}"; exit 75"#;
    #[cfg(windows)]
    const QUEUED: &str = r#"
[Console]::Out.Write('{"indexBuild":"queued","root":"' + $top.Replace('\','\\') + '","queuePlace":3}' + "`n")
exit 75"#;
    let rows = [
        ("missing", "", NotReady::Missing, "missing"),
        ("old-status", answer!(r#"{"initialized":true,"version":"1.0.0","projectPath":""#, r#"","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete"}}"#), NotReady::TooOld("1.0.0".into()), "ready"),
        ("old-question", answer!(r#"1.0.0 (x)"#), NotReady::TooOld("1.0.0".into()), "tests"),
        #[cfg(unix)]
        ("silent-status", "exec sleep 30", NotReady::Silent(3), "ready"),
        ("no-index-status", answer!(r#"{"initialized":false,"version":"1.1.2","lastIndexed":null}"#), NotReady::NoIndex, "ready"),
        ("no-index-question", NO_INDEX, NotReady::NoIndex, "tests"),
        ("incomplete", answer!(r#"{"initialized":true,"version":"1.1.2","projectPath":""#, r#"","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index","detail":"3 files unparsed"}]}}"#), NotReady::Incomplete("incomplete-index: 3 files unparsed".into()), "ready"),
        ("partial-1.1.4", answer!(r#"{"initialized":true,"version":"1.1.4","projectPath":""#, r#"","indexPath":"/o/wo/a/.ccting","lastIndexed":"2026-12-19T04:16:09.415Z","pendingChanges":{"added":0,"modified":0,"removed":0},"worktreeMismatch":null,"rebuildInProgress":false,"index":{"builtWithVersion":"0.2.0","builtWithExtractionVersion":28,"currentExtractionVersion":28,"state":"complete"},"notReadInTime":["reindexRecommended","frameworksChangedSinceIndex","filesNeedingReindex","filesWithParseErrors"]}"#), NotReady::Incomplete("ccting status did not read in time: reindexRecommended, filesNeedingReindex".into()), "ready"),
        ("late-files-needing-reindex", answer!(r#"{"initialized":true,"version":"1.1.4","projectPath":""#, r#"","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false},"notReadInTime":["filesNeedingReindex"]}"#), NotReady::Incomplete("ccting status did not read in time: filesNeedingReindex".into()), "ready"),
        ("stale", answer!(r#"{"initialized":true,"version":"1.1.2","projectPath":""#, r#"","pendingChanges":{"added":0,"modified":2,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}"#), NotReady::Stale("pending changes: 0 added, 2 modified, 0 removed".into()), "ready"),
        ("building", answer!(r#"{"initialized":true,"version":"1.1.2","projectPath":""#, r#"","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":true,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}"#), NotReady::NotYet(NotYetWhy::Building), "ready"),
        ("queued", QUEUED, NotReady::NotYet(NotYetWhy::Queued(3)), "declared"),
        ("plain", PLAIN, NotReady::PlainText("hello".into()), "tests"),
        (
            "stale-layer",
            listing!(r#"{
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
}"#),
            NotReady::Stale("The index layer for /repo/wo/a is being brought up to date over its base's new revision 4dcb5b7a, so it has no answer yet: call again shortly.".into()),
            "tests",
        ),
        (
            "incomplete-listing",
            listing!(r#"{"tests":[{"path":"a.rs","level":"zut","source":"declared"}],"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index","detail":"the index's last build or sync did not finish"}]},"indexState":[]}"#),
            NotReady::Incomplete("incomplete-index: the index's last build or sync did not finish".into()),
            "tests",
        ),
        #[cfg(unix)]
        ("silent-question", "exec sleep 30", NotReady::Silent(3), "declared"),
    ];
    for (name, body, reason, question) in rows {
        let dir = tempfile::tempdir().unwrap();
        let cli = if question == "missing" { CliTing::new(dir.path().join("absent"), dir.path()) } else { script(dir.path(), body) };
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
                assert_eq!(cli.ready(), Err(reason.clone()), "{name}");
            }
            "missing" => {
                assert_eq!(cli.ready(), Err(reason.clone()), "{name}");
                assert_eq!(cli.reach(&[]).unwrap(), Reach::default());
                assert_eq!(cli.passage("x", &[]).unwrap(), Passage::CannotSay);
                let error = cli.test_files(&std::collections::BTreeSet::new()).unwrap_err();
                assert_eq!(error, TingError::NotReady(reason.clone()));
                for token in ["ccting", "PATH", "CJIN_CCTING"] { assert!(error.to_string().contains(token)); }
                assert_eq!(fake.test_files(&std::collections::BTreeSet::new()), Err(TingError::NotReady(reason.clone())));
            }
            "tests" => {
                let error = cli.test_files(&std::collections::BTreeSet::new()).unwrap_err();
                assert_eq!(error, TingError::NotReady(reason.clone()), "{name}");
                assert_eq!(fake.test_files(&std::collections::BTreeSet::new()), Err(TingError::NotReady(reason.clone())), "{name}");
                if name == "old-question" { assert!(error.to_string().contains("1.0.1")); }
                if name == "no-index-question" {
                    assert!(error.to_string().contains("ccting init"));
                    assert_eq!(cli.reach(&["x".into()]), Err(TingError::NotReady(NotReady::NoIndex)));
                    assert_eq!(fake.reach(&["x".into()]), Err(TingError::NotReady(NotReady::NoIndex)));
                }
            }
            "declared" => {
                let error = cli.declared("x").unwrap_err();
                assert_eq!(error, TingError::NotReady(reason.clone()), "{name}");
                assert_eq!(fake.declared("x"), Err(TingError::NotReady(reason.clone())), "{name}");
                assert!(!error.to_string().contains("was stopped at the bound"));
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn later_failures_and_cut_short_are_not_ready() {
    #[cfg(unix)]
    let body = "echo boom >&2; exit 1";
    #[cfg(windows)]
    let body = r#"[Console]::Error.Write("boom`n"); exit 1"#;
    let dir = tempfile::tempdir().unwrap();
    let cli = script(dir.path(), body);
    let reason = match cli.declared("x").unwrap_err() {
        TingError::NotReady(NotReady::Failed(s)) if s.contains("boom") => NotReady::Failed(s),
        other => panic!("unexpected error: {other:?}"),
    };
    let fake = Unready { reason: reason.clone() };
    assert_eq!(fake.ready(), Err(reason.clone()));
    assert_eq!(fake.declared("x"), Err(TingError::NotReady(reason.clone())));
    let end = Instant::now() + Duration::from_secs(3600);
    assert_eq!(fake.declared_all(&["x".into()], "", end), Err(TingError::NotReady(reason.clone())));
    assert_eq!(fake.mentioned_all(&["x".into()], "", end), Err(TingError::NotReady(reason)));
    let reason = NotReady::CutShort("cut".into());
    let fake = Unready { reason: reason.clone() };
    assert_eq!(fake.declared("x"), Err(TingError::NotReady(reason.clone())));
    assert_eq!(fake.declared_all(&["x".into()], "", end), Err(TingError::NotReady(reason.clone())));
    assert_eq!(fake.mentioned_all(&["x".into()], "", end), Err(TingError::NotReady(reason)));
}

#[test]
fn a_cut_placement_is_unplaced_and_the_rest_placed() {
    fn check_placement(ting: &dyn Ting, declaration_cut: &str, mention_cut: &str, query_cut: &str) {
        let names = ["cut".into(), "kept".into()];
        let end = Instant::now() + Duration::from_secs(3600);
        assert_eq!(ting.declared_all(&names, "", end), Ok([
            ("cut".into(), Err(NotReady::CutShort(declaration_cut.into()))),
            ("kept".into(), Ok(vec![Declaration { path: "src/k.rs".into(), qualified: "kept".into() }])),
        ].into()));
        assert_eq!(ting.mentioned_all(&names, "", end), Ok([
            ("cut".into(), Err(NotReady::CutShort(mention_cut.into()))),
            ("kept".into(), Ok(vec!["src/k.rs".into()])),
        ].into()));
        assert_eq!(ting.declared("cut"), Ok(Err(NotReady::CutShort(query_cut.into()))));
    }
    fn fixture() -> Fake {
        Fake {
            declarations: [("kept".into(), vec![Declaration { path: "src/k.rs".into(), qualified: "kept".into() }])].into(),
            cut_short: [("cut".into(), "fake cut".into())].into(),
            ..Fake::default()
        }
    }
    check_placement(&fixture(), "fake cut", "fake cut", "fake cut");
    check_placement(&WithStale { fake: fixture(), stale: vec!["gone.rs".into()] }, "fake cut", "fake cut", "fake cut");
    #[cfg(unix)]
    {
        let dir = tempfile::tempdir().unwrap();
        let cli = script(dir.path(), r#"
case "$1" in
query)
    [ "$*" = "query cut --json --limit 500 -p ${0%/*}" ] || exit 2
    printf '{"results":['
    i=0
    while [ "$i" -lt 500 ]; do
        if [ "$i" -gt 0 ]; then printf ','; fi
        printf '%s' '{"node":{"kind":"function","name":"cut","qualifiedName":"cut","filePath":"src/c.rs"}}'
        i=$((i + 1))
    done
    printf ']}\n' ;;
grep)
    case "$3" in
        *cut*) echo '{"groups":[],"truncated":{"hits":1}}' ;;
        *kept*) echo '{"groups":[{"path":"src/k.rs","symbol":null,"hits":[{"text":"fn kept() {}"}]}]}' ;;
        *) exit 2 ;;
    esac ;;
*) exit 2 ;;
esac
"#);
        check_placement(&cli,
            "ccting grep cut its answer short at ccting for the declarations of cut",
            "ccting grep cut its answer short at ccting for the mentions of cut",
            "ccting query cut its answer short at 500 results for the declarations of cut");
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

#[test]
fn a_sync_then_a_reindex_gives_one_index_and_no_second_sync() {
    let mut failures = Vec::new();
    for (name, persistent, index_first) in [("clears", false, false), ("persistent", true, false), ("index-first", false, true)] {
        let result = std::panic::catch_unwind(|| {
        let dir = tempfile::tempdir().unwrap();
        if persistent { fs::write(dir.path().join("persistent"), "").unwrap(); }
        if index_first { fs::write(dir.path().join("index-first"), "").unwrap(); }
        #[cfg(unix)]
        let body = r#"
 top=${0%/*}
 perl -MTime::HiRes=time -e 'printf "%d\n", time*1000' >> "$top/ask-stamps"
 case "$1" in
   sync) echo sync >> "$top/sync-calls"; touch "$top/synced" ;;
   index) echo index >> "$top/index-calls"; touch "$top/indexed" ;;
   checkpoint)
     if [ -f "$top/synced" ]; then echo '{"fresh":true,"pending":0}';
     else echo '{"fresh":false,"pending":1}'; exit 3; fi ;;
   status)
     recommended=false
     if { [ -f "$top/synced" ] || [ -f "$top/index-first" ]; } && { [ ! -f "$top/indexed" ] || [ -f "$top/persistent" ]; }; then recommended=true; fi
     if [ -f "$top/index-first" ] && [ -f "$top/indexed" ]; then added=1; else added=0; fi
     echo "{\"initialized\":true,\"version\":\"1.1.6\",\"projectPath\":\"$top\",\"pendingChanges\":{\"added\":$added,\"modified\":0,\"removed\":0},\"rebuildInProgress\":false,\"index\":{\"state\":\"complete\",\"reindexRecommended\":$recommended,\"filesNeedingReindex\":0}}" ;;
   *) exit 9 ;;
 esac
"#;
        #[cfg(windows)]
        let body = r#"
 [IO.File]::AppendAllText("$top\ask-stamps", [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds().ToString() + "`n")
 switch ($args[0]) {
   'sync' { [IO.File]::AppendAllText("$top\sync-calls", "sync`n"); [IO.File]::WriteAllText("$top\synced", ''); exit 0 }
   'index' { [IO.File]::AppendAllText("$top\index-calls", "index`n"); [IO.File]::WriteAllText("$top\indexed", ''); exit 0 }
   'checkpoint' {
     if (Test-Path "$top\synced") { [Console]::Out.Write('{"fresh":true,"pending":0}' + "`n") }
     else { [Console]::Out.Write('{"fresh":false,"pending":1}' + "`n"); exit 3 }; exit 0
   }
   'status' {
     $recommended = if (((Test-Path "$top\synced") -or (Test-Path "$top\index-first")) -and (-not (Test-Path "$top\indexed") -or (Test-Path "$top\persistent"))) { 'true' } else { 'false' }
     $added = if ((Test-Path "$top\index-first") -and (Test-Path "$top\indexed")) { 1 } else { 0 }
     [Console]::Out.Write('{"initialized":true,"version":"1.1.6","projectPath":"' + $top.Replace('\','\\') + '","pendingChanges":{"added":' + $added + ',"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":' + $recommended + ',"filesNeedingReindex":0}}' + "`n"); exit 0
   }
   default { exit 9 }
 }
"#;
        let cli = script(dir.path(), body).with_catch_up(Duration::from_secs(5)).with_question_bound(Duration::from_secs(3));
        let fake = Fake::default();
        let with_stale = WithStale { fake: Fake::default(), stale: vec!["src/a.rs".into()] };
        for (implementation, ting, is_cli) in [
            ("cli", &cli as &dyn Ting, true),
            ("fake", &fake as &dyn Ting, false),
            ("with_stale", &with_stale as &dyn Ting, false),
        ] {
            if index_first {
                let expected = if is_cli { Err(NotReady::Stale("pending changes: 1 added, 0 modified, 0 removed".into())) } else { Ok(()) };
                assert_eq!(ting.await_ready(Instant::now() + Duration::from_secs(1), &std::collections::BTreeSet::new()), expected, "{name}, {implementation}");
            }
            let window = Duration::from_secs(if index_first || persistent { 3 } else { 10 });
            let began = Instant::now();
            let bound = (SystemTime::now().duration_since(UNIX_EPOCH).unwrap() + window).as_millis();
            let answer = ting.check_fresh(began + window, &std::collections::BTreeSet::new());
            if is_cli && index_first {
                match answer {
                    Err(TingError::Other(text)) => {
                        let seconds = text.strip_prefix("stale: 1 file pending in Ting's index; still behind after asking Ting to catch up (ccting sync) for up to ")
                            .and_then(|rest| rest.strip_suffix(" s"))
                            .and_then(|number| number.parse::<u64>().ok()).unwrap();
                        assert!((1..=3).contains(&seconds), "{name}, {implementation}");
                    }
                    answer => panic!("{name}, {implementation}: unexpected answer {answer:?}"),
                }
            } else if is_cli && persistent {
                assert_eq!(answer, Err(TingError::NotReady(NotReady::Stale("reindex recommended".into()))), "{name}, {implementation}");
                assert!(began.elapsed() >= window - Duration::from_millis(250), "{name}, {implementation}");
                let stamps = fs::read_to_string(dir.path().join("ask-stamps")).unwrap();
                assert!(!stamps.is_empty(), "{name}, {implementation}");
                assert!(stamps.lines().all(|stamp| stamp.parse::<u128>().unwrap() < bound + cjin_ting_cli::PAUSE.as_millis()), "{name}, {implementation}: {stamps:?} after {bound}");
            } else {
                assert_eq!(answer, Ok(()), "{name}, {implementation}");
            }
            if is_cli { assert!(dir.path().join("index-calls").exists(), "{name}, {implementation}"); }
            if !index_first {
                let expected = if is_cli && persistent { Err(NotReady::Stale("reindex recommended".into())) } else { Ok(()) };
                assert_eq!(ting.await_ready(Instant::now() + Duration::from_secs(1), &std::collections::BTreeSet::new()), expected, "{name}, {implementation}");
            }
        }
        if index_first {
            assert!(!dir.path().join("sync-calls").exists(), "{name}");
        } else {
            assert_eq!(fs::read_to_string(dir.path().join("sync-calls")).unwrap(), "sync\n", "{name}");
        }
        assert_eq!(fs::read_to_string(dir.path().join("index-calls")).unwrap(), "index\n", "{name}");
        });
        if result.is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

