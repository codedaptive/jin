use std::collections::BTreeMap;
use std::fs;

use super::wired_show::wired_show;
use super::SeamError;
use crate::args::ShowArgs;
use crate::integration::scratch_repo::{Scratch, CHECK};
use receipts::{CheckPart, CodePart, LogPart, Outcome, Receipt, RunScope, TestsPart, TimePart, Verdict};

fn publish(repo: &Scratch, scope: RunScope) -> String {
    let names = vec!["t_alpha".to_string()];
    let receipt = Receipt {
        id: String::new(),
        check: CheckPart {
            id: "demo".into(), kind: "command".into(), level: None,
            definition: Default::default(), definition_hash: "ab12".into(),
        },
        code: CodePart {
            before: "c0de".into(), after: "c0de".into(), cover: "whole".into(), paths: vec![],
            files: BTreeMap::new(), commit: None, clean: None, sealed: false,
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
        time: TimePart { started_ms: 1, wall_seconds: 1.0, cpu_seconds: 1.0, build_seconds: None, load: None },
        log: LogPart { chars: 12, hash: "00".into() },
    };
    let sealed = receipts::seal_receipt(receipt);
    receipts::open_store(&repo.0).unwrap()
        .publish(&sealed, &names, scope, b"fixture log\n", &Default::default()).unwrap();
    sealed.receipt.id
}

macro_rules! found_case {
    ($name:ident, $check:expr, $scope:expr, $remove_store:expr, $log:expr, $shared:expr, $expected_log:expr) => {
        #[test]
        fn $name() {
            let repo = Scratch::repo();
            if let Some(check) = $check {
                repo.write("tensile.toml", check);
                repo.add("tensile.toml");
            }
            let id = publish(&repo, $scope);
            if $remove_store {
                fs::remove_dir_all(repo.0.join(".tensile")).unwrap();
            }
            let shown = wired_show(&repo.0, &ShowArgs { receipt: id.clone(), log: $log, json: false }).unwrap();
            assert!(shown.is_some(), "receipt {id} should be found");
            let shown = shown.unwrap();
            assert_eq!(shown.receipt.id, id);
            assert_eq!(shown.receipt.check.id, "demo");
            assert_eq!(shown.receipt.outcome.reason, "fixture passed");
            assert_eq!(shown.shared, $shared);
            assert_eq!(shown.log.as_deref(), $expected_log);
        }
    };
}

found_case!(wired_show_shared_with_log, Some(CHECK), RunScope::Whole, false, true, true, Some(&b"fixture log\n"[..]));
found_case!(wired_show_shared_without_log, Some(CHECK), RunScope::Whole, false, false, true, None);
found_case!(wired_show_shared_after_store_removed, Some(CHECK), RunScope::Whole, true, true, true, None);
found_case!(wired_show_local_with_log, Some(CHECK), RunScope::Failed, false, true, false, Some(&b"fixture log\n"[..]));
found_case!(wired_show_local_without_check_file, None::<&str>, RunScope::Failed, false, true, false, Some(&b"fixture log\n"[..]));
found_case!(wired_show_local_for_removed_check, Some("[[check]]\nid = \"other\"\nkind = \"command\"\nrun = \"true\"\n"), RunScope::Failed, false, true, false, Some(&b"fixture log\n"[..]));

#[test]
fn wired_show_answers_none_for_an_id_no_receipt_has() {
    let repo = Scratch::repo();
    repo.write("tensile.toml", CHECK);
    repo.add("tensile.toml");
    publish(&repo, RunScope::Whole);
    // unknown, traversal, uppercase, wrong length
    for id in ["0000000000000000", "../x", "ABCDEF0123456789", "0123456789abcde"] {
        let result = wired_show(&repo.0, &ShowArgs { receipt: id.into(), log: true, json: false }).unwrap();
        assert!(result.is_none(), "id {id:?}: expected None");
    }
}

#[test]
fn wired_show_outside_git() {
    let outside = Scratch::new();
    let args = ShowArgs { receipt: "0000000000000000".into(), log: false, json: false };
    assert!(matches!(wired_show(&outside.0, &args), Err(SeamError::NotGitRepo)));
}
