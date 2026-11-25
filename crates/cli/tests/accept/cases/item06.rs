//! Item 6: after a rebase that leaves the covered code the same, `ccjin proven <new commit>` says proven and nothing
//! runs.
use crate::support::{cargo_runs, ccjin, git, new_repo, only_receipt_id, run_case, write_file};

const CHECK_FILE: &str = "[[check]]\nid = \"demo\"\nrun = \"cargo test\"\ncovers = [\"src/\"]\n";

const LIB: &str = r#"pub fn add(a: u32, b: u32) -> u32 {
    a + b
}

#[cfg(test)]
mod tests {
    #[test]
    fn t_pass() {
        assert_eq!(super::add(2, 2), 4);
    }
}
"#;

#[test]
#[ignore = "acceptance: make accept"]
fn item_06_a_rebase_keeps_the_proof() {
    run_case(6, |w, c| {
        let files = [("jin.toml", CHECK_FILE), ("src/lib.rs", LIB), ("README.md", "# demo\n")];
        let repo = new_repo(w, "six", &files);
        git(w, &repo, &["checkout", "-q", "-b", "work"]);
        let ran = ccjin(w, &repo, &["run"]);
        c.check(ran.code == Some(0), &format!("ccjin run on branch work exits 0 (proven), saw {}", ran.shown()));
        git(w, &repo, &["add", "-A"]);
        // Empty allowed: a ccjin that wrote no receipt still leaves a branch to rebase.
        git(w, &repo, &["commit", "-q", "--allow-empty", "-m", "receipts"]);
        let id = only_receipt_id(&repo, "demo");
        c.check(!id.is_empty(), "the run leaves one receipt in validation/jin/demo/, saw none or several");

        // main moves on outside the cover; work is rebased onto it.
        git(w, &repo, &["checkout", "-q", "main"]);
        write_file(&repo, "README.md", "# demo, edited on main\n");
        git(w, &repo, &["commit", "-q", "-am", "readme"]);
        git(w, &repo, &["checkout", "-q", "work"]);
        let before = git(w, &repo, &["rev-parse", "HEAD"]);
        git(w, &repo, &["rebase", "-q", "main"]);
        let after = git(w, &repo, &["rev-parse", "HEAD"]);
        c.check(before != after, &format!("the rebase makes a new commit, saw {} both times", after.trim()));

        let runs = cargo_runs(w);
        let proven = ccjin(w, &repo, &["proven", "HEAD"]);
        c.check(
            proven.code == Some(0) && proven.stdout.split_whitespace().any(|w| w == "proven") && !id.is_empty() && proven.stdout.contains(&id),
            &format!("ccjin proven HEAD after the rebase exits 0, says proven, names {id:?}, saw {}", proven.shown()),
        );
        let now = cargo_runs(w);
        c.check(now == runs, &format!("ccjin proven starts nothing ({runs} cargo test calls), saw {now}"));
    });
}
