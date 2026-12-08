//! Item 36: same-key reruns replace without removing or disputing their predecessor.
use std::fs;
use crate::support::{ccjin, git, new_repo, receipt_files, receipt_id, run_case, write_file, Json};

const LIB: &str = r#"#[test]
fn controlled() { assert!(!std::path::Path::new("out/fail").exists()); }
"#;

#[test]
#[ignore = "acceptance: make accept"]
fn item_36_same_key_reruns_keep_and_replace_the_previous_receipt() {
    run_case(36, |w, c| {
        for (fresh, fail) in [(true, false), (false, false), (true, true), (false, true)] {
            let check = format!("[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = \"cargo test\"\ncovers = [\"src/\", \"Cargo.toml\"]\nfresh = {fresh}\n");
            let repo = new_repo(w, &format!("thirty-six-{fresh}-{fail}"), &[("jin.toml", &check), ("src/lib.rs", LIB)]);
            let first = ccjin(w, &repo, &["run"]);
            let before = receipt_files(&repo, "demo");
            c.check(first.code == Some(0) && before.len() == 1, &format!("first run {fresh}/{fail}: {}", first.shown()));
            if before.len() != 1 { continue; }
            let old = receipt_id(&before[0]);
            if fail { write_file(&repo, "out/fail", "fail"); }
            let second = ccjin(w, &repo, if fresh { &["run"] } else { &["run", "--fresh"] });
            let files = receipt_files(&repo, "demo");
            let newer = files.iter().find(|p| **p != before[0]);
            c.check(second.code == Some(if fail { 1 } else { 0 }) && files.len() == 2 && before[0].exists(), &format!("rerun keeps old {fresh}/{fail}: {}", second.shown()));
            let Some(newer) = newer else { continue; };
            let id = receipt_id(newer);
            let json = Json::parse(&fs::read_to_string(newer).unwrap()).unwrap();
            c.check(json.get("replaces").is_some_and(|v| v.strings().contains(&old.as_str())) && json.get("settles").is_none_or(|v| v.strings().is_empty()), &format!("{id} replaces {old} without settles: {json:?}"));
            let show = ccjin(w, &repo, &["show", &old]);
            c.check(show.code == Some(0) && show.stdout.contains(&old), &format!("old receipt remains showable: {}", show.shown()));
            git(w, &repo, &["add", "validation/jin"]);
            git(w, &repo, &["commit", "-q", "-m", "receipts"]);
            for args in [&["status", "--max-age", "1h"][..], &["proven", "HEAD", "--max-age", "1h"]] {
                let answer = ccjin(w, &repo, args);
                c.check(answer.code == Some(if fail { 1 } else { 0 }) && answer.stdout.contains(&id) && !answer.stdout.contains("disputed"), &format!("newer answers {}: {}", args[0], answer.shown()));
            }
            write_file(&repo, "src/lib.rs", &format!("{LIB}\n// covered edit\n"));
            let edited = ccjin(w, &repo, &["run"]);
            let after = receipt_files(&repo, "demo");
            c.check(edited.code == Some(if fail { 1 } else { 0 }) && after.len() == 1 && receipt_id(&after[0]) != id, &format!("covered edit leaves only its new receipt: {}", edited.shown()));
        }
    });
}
