//! Item 30: a new build reruns an old build's check once, while proven accepts its receipt.
use std::fs;

use crate::support::{ccjin, git, new_repo, only_receipt_id, run_case, write_file, Json};

const CHECK_FILE: &str = "[[check]]\nid = \"demo\"\nrun = \"cargo test\"\ncovers = [\"src/\", \"Cargo.toml\"]\n";
const LIB: &str = "#[test]\nfn t_one() {\n    assert_eq!(1 + 1, 2);\n}\n";

#[test]
#[ignore = "acceptance: make accept"]
fn item_30_new_build_reruns_once_and_old_build_still_proves() {
    run_case(30, |w, c| {
        let repo = new_repo(w, "thirty", &[("jin.toml", CHECK_FILE), ("src/lib.rs", LIB)]);
        let first = ccjin(w, &repo, &["run"]);
        c.check(first.code == Some(0), &format!("initial ccjin run exits 0, saw {}", first.shown()));
        git(w, &repo, &["add", "-A"]);
        git(w, &repo, &["commit", "-q", "--allow-empty", "-m", "initial receipt"]);
        let id = only_receipt_id(&repo, "demo");
        if id.is_empty() {
            return c.check(false, "one receipt in validation/jin/demo/, saw none or several");
        }
        let original = repo.join(format!("validation/jin/demo/{id}.json"));
        let full = receipts::read_full_receipt_file(&original).unwrap();
        let sealed = receipts::seal_full_receipt_built(full, "an older unrelated build").unwrap();
        write_file(&repo, &format!("validation/jin/demo/{}.json", sealed.receipt.id), &sealed.text);
        fs::remove_file(&original).unwrap();
        fs::remove_dir_all(repo.join(".jin")).unwrap();
        git(w, &repo, &["add", "-A"]);
        git(w, &repo, &["commit", "-q", "--allow-empty", "-m", "old build receipt"]);

        let proven = ccjin(w, &repo, &["proven", "HEAD"]);
        c.check(proven.code == Some(0), &format!("ccjin proven HEAD accepts an old build, saw {}", proven.shown()));
        for (expected, when) in [(false, "first"), (true, "second")] {
            let ran = ccjin(w, &repo, &["run", "--json"]);
            let json = Json::parse(&ran.stdout).ok();
            let answered = match json.as_ref().and_then(|j| j.get("checks")) {
                Some(Json::Arr(checks)) if checks.len() == 1 => checks[0].get("answered"),
                _ => None,
            };
            c.check(
                ran.code == Some(0) && answered == Some(&Json::Bool(expected)),
                &format!("{when} ccjin run exits 0 with answered={expected}, saw {}", ran.shown()),
            );
        }
    });
}
