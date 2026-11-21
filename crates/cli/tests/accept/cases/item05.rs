//! Item 5: with .tensile/ deleted, the next call builds it again and `tn status` and `tn proven` answer as before; the
//! logs are gone. After a pull that brings a new receipt, the store answers from it without being told.
use std::fs;
use std::path::Path;

use crate::support::{cargo_runs, git, new_repo, only_receipt_id, run_case, tn, write_file, Checks, World};

const CHECK_FILE: &str = "[[check]]\nid = \"demo\"\nrun = \"cargo test\"\n";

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

/// A line every cargo test log holds: seen by `tn show --log` only while the log is in the store.
const LOG_LINE: &str = "test result:";

#[test]
#[ignore = "acceptance: make accept"]
fn item_05_the_store_is_built_again_from_the_directory() {
    run_case(5, |w, c| {
        let repo = new_repo(w, "five", &[("tensile.toml", CHECK_FILE), ("src/lib.rs", LIB)]);
        let id = run_and_commit(c, w, &repo);
        let runs = cargo_runs(w);
        let log = tn(w, &repo, &["show", &id, "--log"]);
        let want = format!("tn show <id> --log prints the log ({LOG_LINE})");
        c.check(log.stdout.contains(LOG_LINE), &format!("{want}, saw {}", log.shown()));
        let status_a = tn(w, &repo, &["status"]);
        let proven_a = tn(w, &repo, &["proven", "HEAD"]);

        let removed = fs::remove_dir_all(repo.join(".tensile"));
        c.check(removed.is_ok(), &format!("the store .tensile/ is there to delete, saw {removed:?}"));
        let status_b = tn(w, &repo, &["status"]);
        let proven_b = tn(w, &repo, &["proven", "HEAD"]);
        for (verb, a, b) in [("tn status", &status_a, &status_b), ("tn proven HEAD", &proven_a, &proven_b)] {
            let same = a.code == Some(0) && b.code == a.code && !id.is_empty() && b.stdout.contains(&id);
            let want = format!("{verb} exits 0 and names receipt {id:?} before and after the store is deleted");
            c.check(same, &format!("{want}, saw before {:?}, after {}", a.code, b.shown()));
        }
        c.check(repo.join(".tensile").is_dir(), "the next calls make .tensile/ again, saw no .tensile/");
        let gone = tn(w, &repo, &["show", &id, "--log"]);
        c.check(!gone.stdout.contains(LOG_LINE), &format!("the log is gone with the store, saw {}", gone.shown()));
        let now = cargo_runs(w);
        c.check(now == runs, &format!("show, status and proven start nothing ({runs} cargo test calls), saw {now}"));

        pull_brings_a_receipt(c, w, &repo, &id);
    });
}

/// `tn run` (exit 0), then the receipt committed; returns its id ("" when there is not exactly one).
fn run_and_commit(c: &mut Checks, w: &World, repo: &Path) -> String {
    let ran = tn(w, repo, &["run"]);
    c.check(ran.code == Some(0), &format!("tn run in {} exits 0 (proven), saw {}", repo.display(), ran.shown()));
    git(w, repo, &["add", "-A"]);
    // Empty allowed: a tn that wrote no receipt still leaves a commit the later steps can ask about.
    git(w, repo, &["commit", "-q", "--allow-empty", "-m", "receipts"]);
    let id = only_receipt_id(repo, "demo");
    c.check(!id.is_empty(), "the run leaves one receipt in validation/tensile/demo/, saw none or several");
    id
}

/// Clone B answers status, then the first folder proves an edit and commits it; after `git pull` B's status names the
/// new receipt, and none of B's calls starts a run.
fn pull_brings_a_receipt(c: &mut Checks, w: &World, repo: &Path, old_id: &str) {
    let b = w.root.join("five-b");
    git(w, &w.root, &["clone", "-q", &repo.display().to_string(), &b.display().to_string()]);
    let runs = cargo_runs(w);
    let first = tn(w, &b, &["status"]);
    c.check(first.code == Some(0), &format!("tn status in clone B exits 0, saw {}", first.shown()));
    let mut started = cargo_runs(w) - runs;

    write_file(repo, "src/lib.rs", &format!("{LIB}\npub fn edited() {{}}\n"));
    let new_id = run_and_commit(c, w, repo);
    c.check(new_id != old_id, &format!("the edit gives a new receipt, saw {new_id:?} after {old_id:?}"));

    let runs = cargo_runs(w);
    git(w, &b, &["pull", "-q", "--ff-only"]);
    let after = tn(w, &b, &["status"]);
    started += cargo_runs(w) - runs;
    c.check(
        after.code == Some(0) && !new_id.is_empty() && after.stdout.contains(&new_id),
        &format!("after git pull, tn status in B exits 0 and names receipt {new_id:?}, saw {}", after.shown()),
    );
    c.check(started == 0, &format!("B's calls start nothing, saw {started} cargo test calls"));
}
