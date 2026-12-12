use std::collections::BTreeMap;
use std::fs;

use super::wired_show::wired_show;
use super::SeamError;
use crate::args::ShowArgs;
use crate::integration::scratch_repo::{Scratch, CHECK};
use crate::integration::staged_fixture_log::staged_fixture_log;
use crate::build_id::this_build;
use receipts::{CheckPart, CodePart, Outcome, Receipt, RunScope, TestsPart, TimePart, Verdict};

#[allow(clippy::needless_update)]
fn publish(repo: &Scratch, scope: RunScope, names: &[&str], results: serde_json::Value) -> String {
    let names: Vec<String> = names.iter().map(|name| (*name).to_string()).collect();
    let mut store = receipts::open_store(&repo.0).unwrap();
    let staged = staged_fixture_log(&store, b"fixture log\n");
    let receipt = Receipt {
        id: String::new(),
        check: CheckPart {
            id: "demo".into(), kind: "command".into(), level: None,
            definition: Default::default(), definition_hash: "ab12".into(),
        },
        code: CodePart {
            before: "c0de".into(), after: "c0de".into(), cover: "whole".into(), paths: vec![],
            files: BTreeMap::new(), commit: None, clean: None, sealed: false,
            ..Default::default()
        },
        platform: receipts::current_platform(),
        tools: BTreeMap::new(),
        machine: "show-fixture".into(),
        outcome: Outcome { verdict: Verdict::Proven, reason: "fixture passed".into(), exit_code: Some(0) },
        tests: TestsPart {
            passed: 1, failed: 0, skipped: 0, failures: vec![],
            list: receipts::test_list_hash(&names), earlier_list: None, missing: vec![],
        },
        selection: "all".into(),
        time: TimePart {
            started_ms: 1,
            wall_seconds: 1.0,
            cpu_seconds: 1.0,
            build_seconds: None,
            load: None,
            ..Default::default()
        },
        log: staged.log.clone(),
        ..Default::default()
    };
    let sealed = receipts::seal_receipt_built(receipt, this_build());
    store.publish_staged(&sealed, &names, scope, staged, &results).unwrap();
    sealed.receipt.id
}

/// Where the scratch check `demo`'s shared receipts are, under the repository root.
const SHARED: Option<&str> = Some("validation/jin/demo");

macro_rules! found_case {
    ($name:ident, $check:expr, $scope:expr, $remove_store:expr, $log:expr, $folder:expr, $expected_log:expr) => {
        #[test]
        fn $name() {
            let repo = Scratch::repo();
            if let Some(check) = $check {
                repo.write("jin.toml", check);
                repo.add("jin.toml");
            }
            let id = publish(&repo, $scope, &["t_alpha"], serde_json::Value::Null);
            if $remove_store {
                fs::remove_dir_all(repo.0.join(".jin")).unwrap();
            }
            let shown = wired_show(
                &repo.0,
                &ShowArgs { target: id.clone(), log: $log, json: false, tests: false, anywhere: false },
            )
            .unwrap();
            assert!(shown.is_some(), "receipt {id} should be found");
            let shown = shown.unwrap();
            assert_eq!(shown.receipt.id, id);
            assert_eq!(shown.receipt.check.id, "demo");
            assert_eq!(shown.receipt.outcome.reason, "fixture passed");
            assert_eq!(shown.folder.as_deref(), $folder);
            assert_eq!(shown.log.as_deref(), $expected_log);
            assert_eq!(shown.tests, None);
            assert!(!shown.for_check);
            assert!(!shown.disputed);
        }
    };
}

found_case!(wired_show_shared_with_log, Some(CHECK), RunScope::Whole, false, true, SHARED, Some(&b"fixture log\n"[..]));
found_case!(wired_show_shared_without_log, Some(CHECK), RunScope::Whole, false, false, SHARED, None);
found_case!(wired_show_shared_after_store_removed, Some(CHECK), RunScope::Whole, true, true, SHARED, None);
found_case!(wired_show_local_with_log, Some(CHECK), RunScope::Failed, false, true, None, Some(&b"fixture log\n"[..]));
found_case!(
    wired_show_local_without_check_file,
    None::<&str>,
    RunScope::Failed,
    false,
    true,
    None,
    Some(&b"fixture log\n"[..])
);
found_case!(
    wired_show_local_for_removed_check,
    Some("[[check]]\nid = \"other\"\nkind = \"command\"\nrun = \"true\"\n"),
    RunScope::Failed,
    false,
    true,
    None,
    Some(&b"fixture log\n"[..])
);

#[test]
fn wired_show_answers_none_for_an_id_no_receipt_has() {
    let repo = Scratch::repo();
    repo.write("jin.toml", CHECK);
    repo.add("jin.toml");
    publish(&repo, RunScope::Whole, &["t_alpha"], serde_json::Value::Null);
    // unknown, traversal, uppercase, wrong length
    for id in ["0000000000000000", "../x", "ABCDEF0123456789", "0123456789abcde"] {
        let result = wired_show(
            &repo.0,
            &ShowArgs { target: id.into(), log: true, json: false, tests: false, anywhere: false },
        )
        .unwrap();
        assert!(result.is_none(), "id {id:?}: expected None");
    }
}

#[test]
fn wired_show_outside_git() {
    let outside = Scratch::new();
    let args = ShowArgs { target: "0000000000000000".into(), log: false, json: false, tests: false, anywhere: false };
    assert!(matches!(wired_show(&outside.0, &args), Err(SeamError::NotGitRepo)));
}

#[test]
fn wired_show_reads_digests_kept_only_in_the_store() {
    let repo = Scratch::repo();
    let id = publish(&repo, RunScope::Failed, &["t_alpha"], serde_json::Value::Null);
    repo.write(&format!(".jin/digests/{id}.json"), r#"{"Cargo.lock":"ab12"}"#);
    let args = ShowArgs { target: id, log: false, json: false, tests: false, anywhere: false };
    let shown = wired_show(&repo.0, &args).unwrap().unwrap();
    assert_eq!(shown.receipt.code.files, BTreeMap::from([("Cargo.lock".into(), "ab12".into())]));
}

#[test]
fn wired_show_reads_shared_test_names_when_requested() {
    for (scope, tests, expected) in [
        (RunScope::Whole, true, Some(vec!["t_alpha".to_string()])),
        (RunScope::Whole, false, None),
        (RunScope::Failed, true, None),
    ] {
        let repo = Scratch::repo();
        repo.write("jin.toml", CHECK);
        repo.add("jin.toml");
        let id = publish(&repo, scope, &["t_alpha"], serde_json::Value::Null);
        let args = ShowArgs { target: id, log: false, json: false, tests, anywhere: false };
        let shown = wired_show(&repo.0, &args).unwrap().unwrap();
        assert_eq!(shown.tests, expected, "tests={tests}");
        assert!(!shown.for_check);
        assert!(!shown.disputed);
    }
}

#[test]
fn wired_show_reads_store_test_names_for_a_store_only_receipt() {
    for (case, names, results, expected) in [
        ("null results", vec!["t_alpha"], serde_json::Value::Null, None),
        ("list hash mismatch", vec!["t_alpha"], serde_json::json!([
            {"name": "t_other", "outcome": "passed", "place": null, "message": null}
        ]), None),
        ("malformed results", vec!["t_alpha"], serde_json::json!([1]), None),
        ("matching results", vec!["t_beta", "t_alpha"], serde_json::json!([
            {"name": "t_beta", "outcome": "failed", "place": "test.rs:1", "message": "failed"},
            {"name": "t_alpha", "outcome": "passed", "place": null, "message": null},
            {"name": "t_alpha", "outcome": "passed", "place": null, "message": null}
        ]), Some(vec!["t_alpha".to_string(), "t_beta".to_string()])),
    ] {
        let repo = Scratch::repo();
        let id = publish(&repo, RunScope::Failed, &names, results);
        let args = ShowArgs { target: id, log: false, json: false, tests: true, anywhere: false };
        let shown = wired_show(&repo.0, &args).unwrap().unwrap();
        assert_eq!(shown.tests, expected, "{case}");
    }
}

#[test]
fn wired_show_finds_current_receipt_by_check() {
    for (change, found) in [(false, true), (true, false)] {
        let repo = Scratch::repo();
        repo.write("jin.toml", CHECK);
        repo.write("src/a.txt", "one\n");
        repo.add("jin.toml");
        repo.add("src/a.txt");
        let args = vec!["run".to_string(), "demo".to_string()];
        let mut out = Vec::new();
        let mut err = Vec::new();
        let moot = crate::moot::MootEnv::default();
        let (folder, world) = (&repo.0, &crate::seam::Wired);
        let code = crate::run_main_env(&args, world, folder, None, None, None, None, 0, &moot, &mut out, &mut err);
        assert_eq!(code, 0,
            "stdout: {:?}, stderr: {:?}", String::from_utf8_lossy(&out), String::from_utf8_lossy(&err));
        if change { repo.write("src/a.txt", "two\n"); }
        let args = ShowArgs { target: "demo".into(), log: false, json: false, tests: false, anywhere: false };
        let shown = wired_show(&repo.0, &args).unwrap();
        assert_eq!(shown.is_some(), found, "changed={change}");
        if let Some(shown) = shown {
            assert!(shown.for_check);
            assert!(!shown.disputed);
            assert_eq!(shown.folder.as_deref(), SHARED);
            assert_eq!(shown.receipt.check.id, "demo");
            assert_eq!(shown.receipt.outcome.verdict, Verdict::Proven);
        }
    }
}

#[test]
fn wired_show_check_refuses_check_file_problems() {
    let repo = Scratch::repo();
    repo.write("jin.toml", &format!("{CHECK}\n{CHECK}"));
    repo.add("jin.toml");
    let args = ShowArgs { target: "demo".into(), log: false, json: false, tests: false, anywhere: false };
    assert!(matches!(wired_show(&repo.0, &args), Err(SeamError::Problems(_))));
}

#[test]
fn wired_show_unknown_check_without_and_with_check_file() {
    for check_file in [false, true] {
        let repo = Scratch::repo();
        if check_file {
            repo.write("jin.toml", CHECK);
            repo.add("jin.toml");
        }
        let args = ShowArgs { target: "nosuch".into(), log: false, json: false, tests: false, anywhere: false };
        assert!(wired_show(&repo.0, &args).unwrap().is_none(), "check_file={check_file}");
    }
}
