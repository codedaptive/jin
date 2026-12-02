//! Item 13: `ccjin reproduce` repeats a receipt in a clean checkout and reports a number past the tolerance. With
//! `--claim`, it does the same for a number claimed elsewhere, with no receipt to start from.
use std::fs;
use std::path::Path;

use crate::support::{ccjin, git, new_repo, only_receipt_id, receipt_files, receipt_id, run_case, Checks, Json, World};

/// A plain `measure` (s15) naming one number, speed, with no limit, as the check file's `numbers` table does. The
/// command prints speed=100 where the git-ignored local.txt is, as in the folder that made the receipt, and speed=50
/// in a clean checkout, which has only what git tracks: ignored files are not hashed, so the receipt's commit's
/// covered code is exactly what ran.
#[cfg(not(windows))]
const CHECK_FILE: &str = r#"[[check]]
id = "speed"
kind = "measure"
numbers = { speed = {} }
run = ["sh", "-c", "if [ -f local.txt ]; then echo 'speed=100 ops'; else echo 'speed=50 ops'; fi"]
"#;

/// Windows' form, with PowerShell for sh.
#[cfg(windows)]
const CHECK_FILE: &str = r#"[[check]]
id = "speed"
kind = "measure"
numbers = { speed = {} }
run = ["powershell", "-NoProfile", "-Command", "if (Test-Path local.txt) { 'speed=100 ops' } else { 'speed=50 ops' }"]
"#;

const IGNORE: &str = "target/\nout/\nlocal.txt\n";

/// new_repo always writes a Cargo package and locks it, and cargo refuses a package with no target.
const LIB: (&str, &str) = ("src/lib.rs", "");

/// A tolerance that 100 against 50 is within: |100 - 50| / max(100, 1) = 0.5. s14 writes the default as "10%" and
/// leaves `--tolerance`'s form open; this case gives it as a percentage the same way.
const WIDE: &str = "60%";

#[test]
#[ignore = "acceptance: make accept"]
fn item_13_reproduce_reports_a_number_past_the_tolerance() {
    run_case(13, |w, c| {
        from_receipt(c, w);
        from_claim(c, w);
    });
}

/// A receipt made with local.txt (speed=100), repeated in a clean checkout (speed=50): past the default tolerance;
/// with `--tolerance 60%` it agrees.
fn from_receipt(c: &mut Checks, w: &World) {
    let files = [("jin.toml", CHECK_FILE), (".gitignore", IGNORE), ("local.txt", "here only\n"), LIB];
    let repo = new_repo(w, "thirteen", &files);
    let ran = ccjin(w, &repo, &["run"]);
    let id = only_receipt_id(&repo, "speed");
    let made = ran.code == Some(0) && !id.is_empty();
    c.check(made, &format!("ccjin run of the measure: exit 0 and one receipt, saw {}", ran.shown()));
    if !made {
        return;
    }
    git(w, &repo, &["add", "-A"]);
    git(w, &repo, &["commit", "-q", "-m", "receipt"]);
    if reproduce(c, w, &repo, &["reproduce", &id], false) {
        reproduce(c, w, &repo, &["reproduce", &id, "--tolerance", WIDE], true);
    }
}

/// No receipt: a claim of speed=100 against the 50 the check prints is past the tolerance; a claim of 52 agrees
/// (|52 - 50| / 52 is under 10%).
fn from_claim(c: &mut Checks, w: &World) {
    let repo = new_repo(w, "thirteen-claim", &[("jin.toml", CHECK_FILE), (".gitignore", IGNORE), LIB]);
    let none = receipt_files(&repo, "speed");
    c.check(none.is_empty(), &format!("the claim's repository starts with no receipt, saw {none:?}"));
    let claim = ["reproduce", "--check", "speed", "--at", "HEAD", "--claim"];
    if reproduce(c, w, &repo, &[&claim[..], &["speed=100"]].concat(), false) {
        reproduce(c, w, &repo, &[&claim[..], &["speed=52"]].concat(), true);
    }
}

/// Runs `ccjin <args>` in `repo` and checks the receipt it writes to validation/jin/speed/: its `reproduces` member
/// says whether it agreed, and `agrees` is what is wanted. A disagreement also names speed and both values in the
/// report. False when ccjin refused the verb or a flag (exit 2), so the steps after it are not tried.
fn reproduce(c: &mut Checks, w: &World, repo: &Path, args: &[&str], agrees: bool) -> bool {
    let label = format!("ccjin {}", args.join(" "));
    let before: Vec<String> = receipt_files(repo, "speed").iter().map(|f| receipt_id(f)).collect();
    let ran = ccjin(w, repo, args);
    if ran.code == Some(2) {
        c.check(false, &format!("{label} runs (wanted a reproduce, not a usage error), saw {}", ran.shown()));
        return false;
    }
    if !agrees {
        let out = &ran.stdout;
        let named = out.contains("speed") && out.contains("100") && out.contains("50");
        c.check(named, &format!("{label} names speed, 100 and 50, saw {}", ran.shown()));
    }
    let new: Vec<_> = receipt_files(repo, "speed").into_iter().filter(|f| !before.contains(&receipt_id(f))).collect();
    let [file] = new.as_slice() else {
        c.check(false, &format!("{label} writes one new receipt in validation/jin/speed/, saw {new:?}"));
        return true;
    };
    let text = fs::read_to_string(file).unwrap_or_default();
    let seen = Json::parse(&text).ok().as_ref().and_then(agreed);
    let want = format!("{label}: the new receipt's reproduces.agreed is {agrees}");
    c.check(seen == Some(agrees), &format!("{want}, saw {seen:?}"));
    true
}

/// The receipt's `reproduces.agreed`. s7 names the fact, whether it agreed, not its key; this case reads it as the
/// boolean member `agreed`.
fn agreed(receipt: &Json) -> Option<bool> {
    match receipt.get("reproduces")?.get("agreed")? {
        Json::Bool(b) => Some(*b),
        _ => None,
    }
}
