use std::fs;

use serde_json::json;

use super::publish_receipt::publish_receipt;
use super::reproduce_verb_support_tests::{invoke, receipt_paths};
use super::scratch_repo::Scratch;
use super::shell_words::shell_words;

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
            repo.write("tensile.toml", &check);
            repo.write("src/speed.txt", "speed=40 ops\n");
            if label != "no commit + --at" {
                repo.write(".gitignore", ".tensile/\nvalidation/tensile/\n");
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
                let paths = receipt_paths(&repo, ".tensile/receipts/speed");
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
            let store = ".tensile/receipts/speed";
            let shared = "validation/tensile/speed";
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
