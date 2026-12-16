// codechi:test zit
use cjin_ting::{Declaration, Note, Passage, Reach, TestFile, Ting, TingError};
use cjin_ting_cli::CliTing;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use ting_fake::Fake;

fn script(top: &Path, body: &str) -> CliTing {
    let path = top.join("ccting");
    fs::write(&path, format!("#!/bin/sh\nset -eu\n{body}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
    CliTing::new(path, top)
}

const ANSWERS: &str = r#"
top=${0%/*}
case "$*" in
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
    assert_eq!(ting.test_files().unwrap(), [
        TestFile { path: "a.rs".into(), level: Some("zut".into()) },
        TestFile { path: "tests/b.rs".into(), level: None },
    ]);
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
    let dir = tempfile::tempdir().unwrap();
    check(&script(dir.path(), ANSWERS));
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
fn missing_program_only_affects_remote_queries() {
    let dir = tempfile::tempdir().unwrap();
    let cli = CliTing::new(dir.path().join("absent"), dir.path());
    assert!(cli.reach(&[]).unwrap().complete);
    assert_eq!(cli.passage("x", &[]).unwrap(), Passage::CannotSay);
    let error = cli.test_files().unwrap_err();
    assert_eq!(error, TingError::NotFound);
    for token in ["ccting", "PATH", "CJIN_CCTING"] {
        assert!(error.to_string().contains(token));
    }
}

#[test]
fn old_version_names_the_required_release() {
    let dir = tempfile::tempdir().unwrap();
    for old in ["1.0.0", "0.9.12"] {
        let cli = script(dir.path(), &format!(r#"[ "$1" = --version ] || exit 1; echo '{old} (x)'"#));
        let error = cli.test_files().unwrap_err();
        assert_eq!(error, TingError::TooOld(old.into()));
        assert!(error.to_string().contains("1.0.1"));
    }
    let newer = script(dir.path(), r#"[ "$1" = --version ] && echo '1.10.0 (x)' && exit 0; echo '{"tests":[]}'"#);
    assert_eq!(newer.test_files().unwrap(), []);
}

#[test]
fn uninitialized_repository_names_the_init_command() {
    let dir = tempfile::tempdir().unwrap();
    let cli = script(dir.path(), r#"
        if [ "$1" = --version ]; then echo '1.0.1 (x)'; exit 0; fi
        echo "✗ Ting not initialized in ${0%/*}" >&2
        exit 1"#);
    for error in [cli.test_files().unwrap_err(), cli.reach(&["x".into()]).unwrap_err()] {
        assert_eq!(error, TingError::NoIndex(dir.path().into()));
        assert!(error.to_string().contains(&format!("ccting init {}", dir.path().display())));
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
