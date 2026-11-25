//! Item 12: a test that ran before and does not run now is named, in a clone that never made the earlier run, in the
//! report and in the new receipt. It is a fact, not a finding: the verdict stays proven and `ccjin run` exits 0.
use std::fs;

use crate::support::{ccjin, git, new_repo, receipt_files, receipt_id, run_case, write_file, Json};

const CHECK_FILE: &str = "[[check]]\nid = \"demo\"\nrun = \"cargo test\"\n";

const LIB: &str = r#"#[cfg(test)]
mod tests {
    #[test]
    fn t_alpha() {
        assert_eq!(1 + 1, 2);
    }

    #[test]
    fn t_beta() {
        assert_eq!(2 + 2, 4);
    }
}
"#;

/// LIB with t_beta deleted.
const LIB_WITHOUT_BETA: &str = r#"#[cfg(test)]
mod tests {
    #[test]
    fn t_alpha() {
        assert_eq!(1 + 1, 2);
    }
}
"#;

#[test]
#[ignore = "acceptance: make accept"]
fn item_12_a_test_gone_since_the_last_run_is_named_in_a_clone() {
    run_case(12, |w, c| {
        let a = new_repo(w, "twelve-a", &[("jin.toml", CHECK_FILE), ("src/lib.rs", LIB)]);
        let ran = ccjin(w, &a, &["run"]);
        c.check(ran.code == Some(0), &format!("ccjin run in A exits 0, saw {}", ran.shown()));
        git(w, &a, &["add", "-A"]);
        // Empty when the run wrote no receipt: the checks below then say what is missing, not git.
        git(w, &a, &["commit", "-q", "--allow-empty", "-m", "receipts"]);
        let in_a: Vec<String> = receipt_files(&a, "demo").iter().map(|f| receipt_id(f)).collect();

        let b = w.root.join("twelve-b");
        git(w, &w.root, &["clone", "-q", &a.to_string_lossy(), &b.to_string_lossy()]);
        write_file(&b, "src/lib.rs", LIB_WITHOUT_BETA);
        let ran = ccjin(w, &b, &["run"]);
        c.check(
            ran.code == Some(0),
            &format!(
                "ccjin run in B exits 0 (proven): a test gone since the last run changes neither the verdict nor the exit code, saw {}",
                ran.shown()
            ),
        );
        c.check(ran.stdout.split_whitespace().any(|w| w == "proven"), &format!("ccjin run in B says proven, saw {}", ran.shown()));
        c.check(ran.stdout.contains("t_beta"), &format!("ccjin run in B names t_beta, saw {}", ran.shown()));

        let new: Vec<_> = receipt_files(&b, "demo").into_iter().filter(|f| !in_a.contains(&receipt_id(f))).collect();
        c.check(new.len() == 1, &format!("one new receipt in B beside A's {in_a:?}, saw {new:?}"));
        if let [file] = new.as_slice() {
            let text = fs::read_to_string(file).unwrap_or_default();
            c.check(text.contains("t_beta"), &format!("the new receipt {} names t_beta", receipt_id(file)));
        }
        // After the receipt checks: B's new receipt answers this call, so it starts no run of its own.
        let ran = ccjin(w, &b, &["run", "--json"]);
        let json = Json::parse(&ran.stdout);
        c.check(
            matches!(json, Ok(Json::Obj(_))),
            &format!("ccjin run --json in B prints one JSON object, saw {}", ran.shown()),
        );
        let exit = json.as_ref().ok().and_then(|j| j.get("exit")).and_then(Json::as_f64);
        c.check(exit == Some(0.0), &format!("ccjin run --json in B gives exit 0 (proven), saw exit {exit:?}"));
    });
}
