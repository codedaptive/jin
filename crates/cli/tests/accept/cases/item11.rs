//! Item 11: `--failed` runs only the failing tests. When they pass it exits 6, and its receipt is in the store only.
use crate::support::{marks, new_repo, run_case, snapshot, snapshot_diff, tn, write_file};

const CHECK_FILE: &str = "[[check]]\nid = \"demo\"\nrun = \"cargo test\"\n";

/// t_flip fails while FLIP is 1 and passes once it is 2; t_pass always passes.
const LIB: &str = r#"pub const FLIP: u32 = VALUE;

#[cfg(test)]
mod tests {
    use super::FLIP;

    #[test]
    fn t_pass() {
        assert_eq!(1 + 1, 2);
    }

    #[test]
    fn t_flip() {
        assert_eq!(FLIP, 2);
    }
}
"#;

fn lib(flip: u32) -> String {
    LIB.replace("VALUE", &flip.to_string())
}

#[test]
#[ignore = "acceptance: make accept"]
fn item_11_failed_runs_only_the_failing_tests() {
    run_case(11, |w, c| {
        let repo = new_repo(w, "eleven", &[("tensile.toml", CHECK_FILE), ("src/lib.rs", &lib(1))]);
        let ran = tn(w, &repo, &["run"]);
        c.check(ran.code == Some(1), &format!("tn run exits 1 (t_flip fails), saw {}", ran.shown()));

        let before = snapshot(&repo.join("validation/tensile"));
        write_file(&repo, "src/lib.rs", &lib(2));
        let ran = tn(w, &repo, &["run", "demo", "--failed"]);
        c.check(ran.code == Some(6), &format!("tn run demo --failed exits 6 (a partial pass), saw {}", ran.shown()));

        let text = marks(w);
        let last = text.lines().rev().find(|l| l.starts_with("cargo test")).unwrap_or("");
        c.check(
            last.contains("t_flip") && !last.contains("t_pass"),
            &format!("the last cargo test names t_flip and not t_pass, saw {last:?}"),
        );
        let after = snapshot(&repo.join("validation/tensile"));
        let diff = snapshot_diff(&before, &after);
        c.check(diff.is_none(), &format!("validation/tensile/ is unchanged by the --failed run, saw {diff:?}"));
    });
}
