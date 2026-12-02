//! Item 2: run again with nothing changed, the check is answered from its receipt: nothing is started and nothing
//! under the folder (the store .jin/ included) is written.
use crate::support::{cargo_runs, ccjin, new_repo, only_receipt_id, run_case, snapshot, snapshot_diff};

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
fn item_02_a_second_run_is_answered_from_the_receipt() {
    run_case(2, |w, c| {
        let repo = new_repo(w, "two", &[("jin.toml", CHECK_FILE), ("src/lib.rs", LIB)]);
        let first = ccjin(w, &repo, &["run"]);
        let runs = cargo_runs(w);
        c.check(
            first.code == Some(0) && runs >= 1,
            &format!("the first ccjin run starts cargo test and exits 0, saw {runs} cargo test calls, {}", first.shown()),
        );
        let id = only_receipt_id(&repo, "demo");
        c.check(!id.is_empty(), "the first run leaves one receipt in validation/jin/demo/, saw none or several");

        let before = snapshot(&repo);
        let again = ccjin(w, &repo, &["run"]);
        c.check(again.code == Some(0), &format!("the second ccjin run exits 0, saw {}", again.shown()));
        let now = cargo_runs(w);
        c.check(now == runs, &format!("the second run starts nothing ({runs} cargo test calls), saw {now}"));
        let diff = snapshot_diff(&before, &snapshot(&repo));
        c.check(diff.is_none(), &format!("the second run writes nothing in the folder, saw {diff:?}"));
        c.check(
            !id.is_empty() && again.stdout.contains(&id),
            &format!("the second run names receipt {id:?}, saw {}", again.shown()),
        );
    });
}
