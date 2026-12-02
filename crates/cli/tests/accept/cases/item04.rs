//! Item 4: a fresh clone of the commit, with a clean folder and no store, gives the same `ccjin status` and
//! `ccjin proven` answers as the clean folder that ran the check, and starts nothing.
use crate::support::{cargo_runs, ccjin, git, new_repo, only_receipt_id, run_case, Checks, Ran};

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

#[test]
#[ignore = "acceptance: make accept"]
fn item_04_a_fresh_clone_gives_the_same_answers() {
    run_case(4, |w, c| {
        let repo = new_repo(w, "four", &[("jin.toml", CHECK_FILE), ("src/lib.rs", LIB)]);
        let ran = ccjin(w, &repo, &["run"]);
        c.check(ran.code == Some(0), &format!("ccjin run exits 0 (proven), saw {}", ran.shown()));
        git(w, &repo, &["add", "-A"]);
        // Empty allowed: a ccjin that wrote no receipt still leaves a commit the later steps can ask about.
        git(w, &repo, &["commit", "-q", "--allow-empty", "-m", "receipts"]);
        let id = only_receipt_id(&repo, "demo");
        c.check(!id.is_empty(), "the run leaves one receipt in validation/jin/demo/, saw none or several");

        let runs = cargo_runs(w);
        let status_a = ccjin(w, &repo, &["status"]);
        let proven_a = ccjin(w, &repo, &["proven", "HEAD"]);
        let clone = w.root.join("four-clone");
        git(w, &w.root, &["clone", "-q", &repo.display().to_string(), &clone.display().to_string()]);
        let status_b = ccjin(w, &clone, &["status"]);
        let proven_b = ccjin(w, &clone, &["proven", "HEAD"]);

        for (verb, a, b) in [("ccjin status", &status_a, &status_b), ("ccjin proven HEAD", &proven_a, &proven_b)] {
            answers(c, &format!("{verb} in the folder that ran"), a, &id);
            answers(c, &format!("{verb} in the fresh clone"), b, &id);
            c.check(a.code == b.code, &format!("{verb} exits the same in both, saw {:?} and {:?}", a.code, b.code));
        }
        let now = cargo_runs(w);
        c.check(now == runs, &format!("status and proven start nothing ({runs} cargo test calls), saw {now}"));
        let porcelain = git(w, &clone, &["status", "--porcelain"]);
        let want = "the clone stays clean (git status --porcelain empty)";
        c.check(porcelain.is_empty(), &format!("{want}, saw {porcelain:?}"));
    });
}

/// One answer: exit 0, naming the check demo, the verdict proven and the receipt `id`.
fn answers(c: &mut Checks, label: &str, ran: &Ran, id: &str) {
    let out = &ran.stdout;
    let names = out.contains("demo") && out.split_whitespace().any(|w| w == "proven") && !id.is_empty() && out.contains(id);
    let ok = ran.code == Some(0) && names;
    c.check(ok, &format!("{label} exits 0 and names demo, proven and receipt {id:?}, saw {}", ran.shown()));
}
