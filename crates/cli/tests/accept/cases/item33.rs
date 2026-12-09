//! Item 33: a test that fails and then passes when rerun alone makes the check `flaky`, exit 7, with the test listed;
//! a second `ccjin run` answers from that receipt with exit 7 and starts nothing. With `--flaky-ok`, or
//! `flaky_ok = true` in the check, it exits 0, and setting `flaky_ok` runs nothing again. A `flaky` receipt merged
//! beside a `failed` one on the same code makes the check `disputed`.
use std::path::Path;

use crate::support::{cargo_runs, ccjin, git, new_repo, run_case, write_file, Checks, World};

const CHECK: &str = "[[check]]\nid = \"demo\"\nrun = \"cargo test\"\ncovers = [\"src/\", \"Cargo.toml\"]\n";

/// `t_flaky` fails in any folder whose path ends in `-failed`. Elsewhere it fails the first time it runs in a folder
/// and passes from then on: the first run leaves a marker under `out/`, which `.gitignore` keeps out of git and
/// which no cover takes in. The folder is not part of the key (spec s8), so both folders' receipts match one code.
const LIB: &str = r#"#[cfg(test)]
mod tests {
    #[test]
    fn t_flaky() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        assert!(!dir.to_string_lossy().ends_with("-failed"), "fails in this folder");
        let marker = dir.join("out/flaky-once");
        if !marker.exists() {
            std::fs::create_dir_all(dir.join("out")).unwrap();
            std::fs::write(&marker, "").unwrap();
            panic!("fails the first time");
        }
    }

    #[test]
    fn t_steady() {}
}
"#;

/// The next line exit 7 ends with (spec s9).
const NEXT: &str = "next: a test passed only when run again: see ccjin show demo; fix it, or count it with --flaky-ok";

#[test]
#[ignore = "acceptance: make accept"]
fn item_33_a_test_that_passes_on_its_rerun_makes_the_check_flaky() {
    run_case(33, |w, c| {
        let repo = new_repo(w, "thirty-three", &[("jin.toml", CHECK), ("src/lib.rs", LIB)]);
        let failing = w.root.join("thirty-three-failed");
        git(w, &w.root, &["clone", "-q", &repo.to_string_lossy(), &failing.to_string_lossy()]);

        let first = ccjin(w, &repo, &["run"]);
        c.check(
            first.code == Some(7) && first.stdout.contains("t_flaky") && first.stdout.lines().last() == Some(NEXT),
            &format!("the first run is flaky, exit 7, lists t_flaky and ends with the next line, saw {}", first.shown()),
        );
        answered(c, w, &repo, &["run"], 7, "a second run");
        answered(c, w, &repo, &["run", "--flaky-ok"], 0, "a run with --flaky-ok");
        write_file(&repo, "jin.toml", &format!("{CHECK}flaky_ok = true\n"));
        answered(c, w, &repo, &["run"], 0, "a run with flaky_ok = true in the check");
        write_file(&repo, "jin.toml", CHECK);

        git(w, &repo, &["add", "validation/jin"]);
        git(w, &repo, &["commit", "-q", "-m", "flaky receipt"]);
        for (name, value) in [("user.name", "ccjin accept"), ("user.email", "accept@ccjin.invalid"), ("commit.gpgsign", "false")] {
            git(w, &failing, &["config", name, value]);
        }
        let failed = ccjin(w, &failing, &["run"]);
        c.check(failed.code == Some(1), &format!("the run in the -failed folder exits 1, saw {}", failed.shown()));
        git(w, &failing, &["add", "-A"]);
        git(w, &failing, &["commit", "-q", "-m", "failed receipt"]);
        git(w, &repo, &["pull", "-q", "--no-rebase", "--no-edit", &failing.to_string_lossy(), "main"]);
        let status = ccjin(w, &repo, &["status"]);
        c.check(
            status.code == Some(5) && status.stdout.contains("disputed"),
            &format!("the flaky receipt beside the failed one is disputed, exit 5, saw {}", status.shown()),
        );
    });
}

/// `ccjin <args>` in `repo` exits `code` and starts no `cargo test`: a receipt answers it.
fn answered(c: &mut Checks, w: &World, repo: &Path, args: &[&str], code: i32, what: &str) {
    let before = cargo_runs(w);
    let ran = ccjin(w, repo, args);
    c.check(
        ran.code == Some(code) && cargo_runs(w) == before,
        &format!("{what} exits {code} and starts nothing, saw {}", ran.shown()),
    );
}
