use std::fs;

use serde_json::json;

use super::publish_receipt::publish_receipt;
use super::reproduce_verb_support_tests::{invoke, receipt_paths};
use super::scratch_repo::Scratch;
use super::shell_words::shell_words;

#[test]
fn reproduce_verb_without_at_suggests_head_when_receipt_commit_has_no_check_file() {
    let rows = ["HEAD has a check file", "HEAD has no check file", "explicit commit has no check file"];
    let mut failures = Vec::new();
    for name in rows {
        let result = std::panic::catch_unwind(|| {
            let repo = Scratch::repo();
            let home = Scratch::new();
            repo.write(".gitignore", ".jin/\nvalidation/jin/\n");
            repo.write("unrelated.txt", "first commit\n");
            repo.commit("commit A");
            let a = repo.head();
            let check = format!(
                "[[check]]\nid = \"speed\"\nkind = \"measure\"\nnumbers = {{ speed = {{}} }}\nrun = {:?}\n",
                shell_words("cat src/speed.txt", "type src\\speed.txt")
            );
            repo.write("jin.toml", &check);
            repo.write("src/speed.txt", "speed=40 ops\n");
            repo.add("jin.toml");
            repo.add("src/speed.txt");
            let (code, out, err) = invoke(&repo, &home, &["run"]);
            assert_eq!(code, 0, "{name}: {out} {err}");
            let paths = receipt_paths(&repo, ".jin/receipts/speed");
            assert_eq!(paths.len(), 1, "{name}: {paths:?}");
            let receipt: serde_json::Value = serde_json::from_slice(&fs::read(&paths[0]).unwrap()).unwrap();
            assert_eq!(receipt["code"]["commit"], a, "{name}");
            let id = paths[0].file_stem().unwrap().to_str().unwrap();
            if name != "HEAD has no check file" {
                repo.commit("commit B");
            }
            let args = if name == "explicit commit has no check file" {
                vec!["reproduce", id, "--at", &a]
            } else {
                vec!["reproduce", id]
            };
            let (code, out, err) = invoke(&repo, &home, &args);
            assert_eq!(code, 6, "{name}: {out} {err}");
            assert!(out.contains("has no jin.toml"), "{name}: {out} {err}");
            let expected = if name == "HEAD has a check file" {
                format!("next: ccjin reproduce {id} --at HEAD")
            } else {
                "next: add a jin.toml, then: ccjin run".to_string()
            };
            assert_eq!(out.lines().last(), Some(expected.as_str()), "{name}: {out} {err}");
        });
        if result.is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "reproduce no-check-file cases failed: {failures:?}");
}

#[test]
fn reproduce_verb_at_reproduces_where_the_commit_holds_the_receipts_code() {
    let check = format!(
        "[[check]]\nid = \"speed\"\nkind = \"measure\"\nnumbers = {{ speed = {{}} }}\nrun = {:?}\n",
        shell_words("cat src/speed.txt", "type src\\speed.txt")
    );
    let cases = ["match", "mismatch", "clean receipt elsewhere", "absent", "no commit + --at"];
    let mut failures = Vec::new();
    for label in cases {
        let result = std::panic::catch_unwind(|| {
            let repo = Scratch::repo();
            let home = Scratch::new();
            repo.write("jin.toml", &check);
            repo.write("src/speed.txt", "speed=40 ops\n");
            if label != "no commit + --at" {
                repo.write(".gitignore", ".jin/\nvalidation/jin/\n");
            }
            repo.commit("commit A");
            let a = repo.head();
            if label != "clean receipt elsewhere" && label != "no commit + --at" {
                repo.write("src/speed.txt", "speed=50 ops\n");
            }
            let id = if label == "no commit + --at" {
                publish_receipt(&repo.0, &check, receipts::Verdict::Proven, &[])
            } else {
                let (code, out, err) = invoke(&repo, &home, &["run"]);
                assert_eq!(code, 0, "{label}: {out} {err}");
                let paths = receipt_paths(&repo, ".jin/receipts/speed");
                assert_eq!(paths.len(), 1, "{label}: {paths:?}");
                let receipt: serde_json::Value = serde_json::from_slice(&fs::read(&paths[0]).unwrap()).unwrap();
                assert_eq!(receipt["code"]["commit"], a, "{label}: {receipt}");
                assert_eq!(receipt["code"]["clean"], label == "clean receipt elsewhere", "{label}: {receipt}");
                paths[0].file_stem().unwrap().to_str().unwrap().to_owned()
            };
            if label == "clean receipt elsewhere" {
                repo.write("src/speed.txt", "speed=50 ops\n");
            }
            if label != "no commit + --at" {
                repo.commit("commit B");
            }
            let b = repo.head();
            let store = ".jin/receipts/speed";
            let shared = "validation/jin/speed";
            let before_store = receipt_paths(&repo, store);
            let before_shared = receipt_paths(&repo, shared);
            if label == "no commit + --at" {
                let receipt: serde_json::Value = serde_json::from_slice(&fs::read(&before_store[0]).unwrap()).unwrap();
                assert!(receipt["code"]["commit"].is_null(), "{label}: {receipt}");
            }
            let mut args = vec!["reproduce", id.as_str()];
            if label != "absent" {
                args.extend(["--at", if label == "mismatch" { &a } else { &b }]);
            }
            let (code, out, err) = invoke(&repo, &home, &args);
            if label == "match" || label == "no commit + --at" {
                assert_eq!(code, 0, "{label}: {out} {err}");
                let new: Vec<_> = receipt_paths(&repo, store).into_iter()
                    .filter(|path| !before_store.contains(path)).collect();
                assert_eq!(new.len(), 1, "{label}: {new:?}");
                let receipt: serde_json::Value = serde_json::from_slice(&fs::read(&new[0]).unwrap()).unwrap();
                assert_eq!(receipt["reproduces"]["repeats"], json!({"receipt": id}), "{label}: {receipt}");
                assert_eq!(receipt["code"]["commit"], b, "{label}: {receipt}");
            } else {
                assert_eq!(code, 5, "{label}: {out} {err}");
                assert!(out.lines().any(|line| line == format!("cannot reproduce receipt {id} from its commit")), "{label}: {out} {err}");
                let reason = if label == "absent" {
                    "  cannot reproduce: the receipt's folder was not clean and its commit's covered code is not what ran"
                } else {
                    "  cannot reproduce: the covered code at the --at commit is not what the receipt ran"
                };
                assert!(out.lines().any(|line| line == reason), "{label}: {out} {err}");
                let after_store = receipt_paths(&repo, store);
                let after_shared = receipt_paths(&repo, shared);
                assert!(after_store.iter().all(|path| before_store.contains(path)), "{label}: {after_store:?}");
                assert!(after_shared.iter().all(|path| before_shared.contains(path)), "{label}: {after_shared:?}");
            }
        });
        if result.is_err() {
            failures.push(label);
        }
    }
    assert!(failures.is_empty(), "reproduce --at cases failed: {failures:?}");
}
