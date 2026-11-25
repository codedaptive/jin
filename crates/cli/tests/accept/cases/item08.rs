//! Item 8: a run of only skipped tests is `no tests`, exit 4; a run that prints a broken phrase is `broken`, exit 5.
//! Neither answers a later run, and each replaces the check's older receipt in validation/tensile/; when the code
//! returns to the earlier pass's code, that pass answers again, written back from the store (spec s7), with no run.
//! A missing tool is `not available`, exit 3, and writes nothing to the directory.
use std::fs;
use std::path::Path;

use crate::support::{
    cargo_runs, new_repo, only_receipt_id, receipt_files, receipt_id, run_case, snapshot, snapshot_diff, tn, write_file,
    Checks, Ran, World,
};

/// `demo` plain; `brk` prints its broken phrase while the file BREAK exists; `na` needs a tool no machine has.
#[cfg(not(windows))]
const CHECK_FILE: &str = r#"[[check]]
id = "demo"
run = "cargo test"

[[check]]
id = "brk"
run = ["sh", "-c", "if [ -f BREAK ]; then echo ACCEPT-BROKEN-PHRASE; fi; exec cargo test"]
runner = "cargo"
broken_when = ["ACCEPT-BROKEN-PHRASE"]

[[check]]
id = "na"
run = "cargo test"
tools = ["tensile-accept-no-such-tool"]
"#;

/// Windows' form, with PowerShell for sh: `brk` exits with cargo's code, as sh's exec does.
#[cfg(windows)]
const CHECK_FILE: &str = r#"[[check]]
id = "demo"
run = "cargo test"

[[check]]
id = "brk"
run = ["powershell", "-NoProfile", "-Command", "if (Test-Path BREAK) { 'ACCEPT-BROKEN-PHRASE' }; cargo test; exit $LASTEXITCODE"]
runner = "cargo"
broken_when = ["ACCEPT-BROKEN-PHRASE"]

[[check]]
id = "na"
run = "cargo test"
tools = ["tensile-accept-no-such-tool"]
"#;

const LIB: &str = r#"#[cfg(test)]
mod tests {
    #[test]
    fn t_pass() {
        assert_eq!(2 + 2, 4);
    }
}
"#;

#[test]
#[ignore = "acceptance: make accept"]
fn item_08_no_tests_broken_and_not_available() {
    run_case(8, |w, c| {
        let repo = new_repo(w, "eight", &[("tensile.toml", CHECK_FILE), ("src/lib.rs", LIB)]);
        no_tests(c, w, &repo);
        broken(c, w, &repo);
        not_available(c, w, &repo);
    });
}

/// demo passes; with its only test ignored it is `no tests` (exit 4) twice, each a run; restored, the old pass
/// answers again, written back.
fn no_tests(c: &mut Checks, w: &World, repo: &Path) {
    let (ran, _) = run_check(w, repo, "demo");
    c.check(ran.code == Some(0), &format!("demo passes first (exit 0), saw {}", ran.shown()));
    let pass_id = only_receipt_id(repo, "demo");
    write_file(repo, "src/lib.rs", &LIB.replace("#[test]", "#[test]\n    #[ignore]"));
    let (ran, _) = run_check(w, repo, "demo");
    let no_tests = ran.code == Some(4) && ran.stdout.contains("no tests");
    c.check(no_tests, &format!("with the only test ignored: exit 4 and \"no tests\", saw {}", ran.shown()));
    replaced(c, repo, "demo", &pass_id);
    let (ran, started) = run_check(w, repo, "demo");
    let again = ran.code == Some(4) && started >= 1;
    let want = "no tests answers nothing: runs again, exit 4";
    c.check(again, &format!("{want}, saw {started} cargo test calls, {}", ran.shown()));
    write_file(repo, "src/lib.rs", LIB);
    let (ran, started) = run_check(w, repo, "demo");
    let ids = receipt_ids(repo, "demo");
    let answered = ran.code == Some(0) && started == 0 && ids.contains(&pass_id);
    let want = "test restored: the old pass answers, written back, exit 0, no cargo test calls, its receipt back in \
                validation/tensile/demo/";
    c.check(
        answered,
        &format!("{want}, saw {started} cargo test calls, receipts {ids:?} (pass {pass_id:?}), {}", ran.shown()),
    );
}

/// brk passes; with BREAK it is `broken` (exit 5) twice, each a run; with BREAK gone, the old pass answers again,
/// written back.
fn broken(c: &mut Checks, w: &World, repo: &Path) {
    let (ran, _) = run_check(w, repo, "brk");
    c.check(ran.code == Some(0), &format!("brk passes first (exit 0), saw {}", ran.shown()));
    let pass_id = only_receipt_id(repo, "brk");
    write_file(repo, "BREAK", "");
    let (ran, _) = run_check(w, repo, "brk");
    let broke = ran.code == Some(5) && ran.stdout.contains("broken");
    c.check(broke, &format!("with the broken phrase printed: exit 5 and \"broken\", saw {}", ran.shown()));
    replaced(c, repo, "brk", &pass_id);
    let (ran, started) = run_check(w, repo, "brk");
    let again = ran.code == Some(5) && started >= 1;
    let want = "broken answers nothing: runs again, exit 5";
    c.check(again, &format!("{want}, saw {started} cargo test calls, {}", ran.shown()));
    let removed = fs::remove_file(repo.join("BREAK"));
    c.check(removed.is_ok(), &format!("BREAK is there to remove, saw {removed:?}"));
    let (ran, started) = run_check(w, repo, "brk");
    let ids = receipt_ids(repo, "brk");
    let answered = ran.code == Some(0) && started == 0 && ids.contains(&pass_id);
    let want = "BREAK gone: the old pass answers, written back, exit 0, no cargo test calls, its receipt back in \
                validation/tensile/brk/";
    c.check(
        answered,
        &format!("{want}, saw {started} cargo test calls, receipts {ids:?} (pass {pass_id:?}), {}", ran.shown()),
    );
}

/// na needs a missing tool: exit 3, "not available", and validation/tensile/ is left as it was.
fn not_available(c: &mut Checks, w: &World, repo: &Path) {
    let dir = repo.join("validation/tensile");
    let before = snapshot(&dir);
    let (ran, _) = run_check(w, repo, "na");
    let missing = ran.code == Some(3) && ran.stdout.contains("not available");
    c.check(missing, &format!("a missing tool: exit 3 and \"not available\", saw {}", ran.shown()));
    let diff = snapshot_diff(&before, &snapshot(&dir));
    c.check(diff.is_none(), &format!("not available writes nothing under validation/tensile/, saw {diff:?}"));
    let files = receipt_files(repo, "na");
    c.check(files.is_empty(), &format!("no receipt in validation/tensile/na/, saw {files:?}"));
}

/// `tn run <check>` and how many cargo test calls it started.
fn run_check(w: &World, repo: &Path, check: &str) -> (Ran, usize) {
    let before = cargo_runs(w);
    let ran = tn(w, repo, &["run", check]);
    (ran, cargo_runs(w) - before)
}

/// The check's folder holds one receipt, and it is not `old`: the new run replaced the earlier receipt.
fn replaced(c: &mut Checks, repo: &Path, check: &str, old: &str) {
    let ids = receipt_ids(repo, check);
    let ok = ids.len() == 1 && !old.is_empty() && ids[0] != old;
    c.check(ok, &format!("one receipt in validation/tensile/{check}/, replacing {old:?}, saw {ids:?}"));
}

/// The ids of the receipts in validation/tensile/<check>/.
fn receipt_ids(repo: &Path, check: &str) -> Vec<String> {
    receipt_files(repo, check).iter().map(|f| receipt_id(f)).collect()
}
