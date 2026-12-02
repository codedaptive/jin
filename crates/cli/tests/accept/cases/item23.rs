//! Item 23: a receipt with a mismatched or missing build signature proves nothing.
use std::fs;

use crate::support::{ccjin, git, new_repo, only_receipt_id, run_case, without_member, write_file, Json};

const CHECK_FILE: &str = "[[check]]\nid = \"demo\"\nrun = \"cargo test\"\ncovers = [\"src/\", \"Cargo.toml\"]\n";
const LIB: &str = "#[test]\nfn t_one() {\n    assert_eq!(1 + 1, 2);\n}\n";

#[test]
#[ignore = "acceptance: make accept"]
fn item_23_invalid_or_missing_signature_proves_nothing() {
    run_case(23, |w, c| {
        let repo = new_repo(w, "twentythree", &[("jin.toml", CHECK_FILE), ("src/lib.rs", LIB)]);
        let ran = ccjin(w, &repo, &["run"]);
        c.check(ran.code == Some(0), &format!("ccjin run exits 0, saw {}", ran.shown()));
        git(w, &repo, &["add", "-A"]);
        git(w, &repo, &["commit", "-q", "--allow-empty", "-m", "signed receipt"]);
        let proven = ccjin(w, &repo, &["proven", "HEAD"]);
        c.check(proven.code == Some(0), &format!("ccjin proven HEAD accepts the signed receipt, saw {}", proven.shown()));

        let id = only_receipt_id(&repo, "demo");
        if id.is_empty() {
            return c.check(false, "one receipt in validation/jin/demo/, saw none or several");
        }
        let path = format!("validation/jin/demo/{id}.json");
        let text = fs::read_to_string(repo.join(&path)).unwrap();
        let json = Json::parse(&text).unwrap();
        let Some(signature) = json.get("signature").and_then(Json::as_str) else {
            return c.check(false, "the new receipt has a signature");
        };
        let wrong = receipts::sign(&id, "an older unrelated build");
        let altered = text.replacen(&format!("\"{signature}\""), &format!("\"{wrong}\""), 1);
        write_file(&repo, &path, &altered);
        git(w, &repo, &["add", "-A"]);
        git(w, &repo, &["commit", "-q", "--allow-empty", "-m", "wrong signature"]);
        let proven = ccjin(w, &repo, &["proven", "HEAD"]);
        c.check(proven.code == Some(6), &format!("ccjin proven HEAD rejects a mismatched signature, saw {}", proven.shown()));
        let status = ccjin(w, &repo, &["status", "--json"]);
        let json = Json::parse(&status.stdout).ok();
        let verdict = match json.as_ref().and_then(|j| j.get("checks")) {
            Some(Json::Arr(checks)) if checks.len() == 1 => checks[0].get("verdict").and_then(Json::as_str),
            _ => None,
        };
        c.check(status.code == Some(6) && verdict == Some("unproven"), &format!("ccjin status reports unproven, saw {}", status.shown()));

        let unsigned = without_member(&altered, "signature").unwrap();
        write_file(&repo, &path, &unsigned);
        git(w, &repo, &["add", "-A"]);
        git(w, &repo, &["commit", "-q", "--allow-empty", "-m", "missing signature"]);
        let proven = ccjin(w, &repo, &["proven", "HEAD"]);
        c.check(proven.code == Some(6), &format!("ccjin proven HEAD rejects a missing signature, saw {}", proven.shown()));
    });
}
