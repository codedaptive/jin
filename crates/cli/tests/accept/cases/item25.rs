//! Item 25: a `covers` glob covers the files it matches and nothing else, `ccjin proven HEAD` in a fresh clone agrees
//! with `ccjin status`, and a glob using `**` is refused with the fix.
use std::path::Path;

use crate::support::{ccjin, git, marks, new_repo, run_case, write_file, Checks, Ran, World};

/// A command check that needs nothing beyond the platform's shell (as item 9's does): it appends RAN to
/// $CCJIN_ACCEPT_MARK, so the case counts the runs ccjin started. `src/*.rs` matches src/a.rs and src/lib.rs, not
/// src/sub/b.rs or README.
#[cfg(not(windows))]
const CHECK_FILE: &str = r#"[[check]]
id = "globs"
kind = "command"
run = ["sh", "-c", "echo item25-ran >> \"$CCJIN_ACCEPT_MARK\""]
covers = ["src/*.rs"]
"#;

/// Windows' form, with PowerShell for sh.
#[cfg(windows)]
const CHECK_FILE: &str = r#"[[check]]
id = "globs"
kind = "command"
run = ["powershell", "-NoProfile", "-Command", "'item25-ran' | Out-File -Append -Encoding ascii $env:CCJIN_ACCEPT_MARK"]
covers = ["src/*.rs"]
"#;

/// The line the check appends to the marks file on each run.
const RAN: &str = "item25-ran";

/// The checks crate's what, and the end of its fix, for a glob using `**` (crates/checks/src/as_paths.rs).
const STAR_WHAT: &str = "a glob may not use **";
const STAR_FIX: &str = "write crates/*/src";

const A: &str = "pub fn a() {}\n";
const B: &str = "pub fn b() {}\n";
const README: &str = "# demo\n";

#[test]
#[ignore = "acceptance: make accept"]
fn item_25_covers_globs() {
    run_case(25, |w, c| {
        // The empty lib is there so the repository is a crate cargo can make a lockfile for.
        let files =
            [("jin.toml", CHECK_FILE), ("src/lib.rs", ""), ("src/a.rs", A), ("src/sub/b.rs", B), ("README", README)];
        let repo = new_repo(w, "twentyfive", &files);
        run_globs(c, w, &repo, true, "the first run");
        git(w, &repo, &["add", "-A"]);
        // Empty allowed: a ccjin that wrote no receipt still leaves a commit the clone can ask about.
        git(w, &repo, &["commit", "-q", "--allow-empty", "-m", "receipts"]);
        clone_agrees(c, w, &repo);

        for (rel, text, rerun) in [("src/a.rs", A, true), ("src/sub/b.rs", B, false), ("README", README, false)] {
            write_file(&repo, rel, &format!("{text}// edited\n"));
            run_globs(c, w, &repo, rerun, &format!("{rel} edited"));
            write_file(&repo, rel, text);
        }

        write_file(&repo, "jin.toml", &CHECK_FILE.replace("src/*.rs", "src/**"));
        let ran = ccjin(w, &repo, &["checks"]);
        let both = format!("{}{}", ran.stdout, ran.stderr);
        let fixed = ran.code == Some(2) && both.contains(STAR_WHAT) && both.contains(STAR_FIX);
        c.check(fixed, &format!("src/**: ccjin checks exits 2 with {STAR_WHAT:?} and {STAR_FIX:?}, saw {}", saw(&ran)));
    });
}

/// `ccjin run` after `after`: it exits 0, and runs the check when `rerun`, answers from the receipt when not.
fn run_globs(c: &mut Checks, w: &World, repo: &Path, rerun: bool, after: &str) {
    let before = runs(w);
    let ran = ccjin(w, repo, &["run"]);
    let started = runs(w) - before;
    let (ok, want) = if rerun { (started == 1, "runs once") } else { (started == 0, "runs nothing") };
    let shown = saw(&ran);
    c.check(ok && ran.code == Some(0), &format!("after {after}, ccjin run {want}, exit 0; saw {started} runs, {shown}"));
}

/// `ccjin proven HEAD` in a fresh clone and `ccjin status` in the repository both answer proven, exit 0.
fn clone_agrees(c: &mut Checks, w: &World, repo: &Path) {
    let clone = w.root.join("twentyfive-b");
    git(w, &w.root, &["clone", "-q", &repo.display().to_string(), &clone.display().to_string()]);
    let status = ccjin(w, repo, &["status"]);
    let proven = ccjin(w, &clone, &["proven", "HEAD"]);
    for (verb, ran) in [("ccjin status in the repo", &status), ("ccjin proven HEAD in a clone", &proven)] {
        let ok = ran.code == Some(0) && ran.stdout.contains("proven");
        c.check(ok, &format!("{verb}: exit 0, proven; saw {}", saw(ran)));
    }
}

/// How many times the check has run in this world.
fn runs(w: &World) -> usize {
    marks(w).lines().filter(|line| *line == RAN).count()
}

/// The exit code and the start of each stream, short enough that a failure fits the report line.
fn saw(ran: &Ran) -> String {
    let start = |s: &str| s.chars().take(100).collect::<String>();
    format!("exit {:?}, out {:?}, err {:?}", ran.code, start(&ran.stdout), start(&ran.stderr))
}
