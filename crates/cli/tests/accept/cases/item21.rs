//! Item 21: a check with two `platforms` is unproven with one platform's receipt and proven with both. `--here` exits
//! 6 on a machine whose platform has no receipt. A change to `rust-toolchain.toml` makes a cargo check run again
//! though its `covers` does not name the file.
use std::fs;
use std::path::Path;

use receipts::current_platform;

use crate::support::{cargo_runs, ccjin, git, new_repo, only_receipt_id, other_platform_receipt, run_case, write_file};
use crate::support::{Checks, Ran, World};

const LIB: &str = "pub fn one() -> u32 {\n    1\n}\n\n#[test]\nfn t_one() {\n    assert_eq!(one(), 1);\n}\n";

#[test]
#[ignore = "acceptance: make accept"]
fn item_21_platforms_here_and_the_toolchain_pin() {
    run_case(21, |w, c| {
        two_platforms(c, w);
        here(c, w);
        toolchain_pin(c, w);
    });
}

/// A platform name that is not this machine's: the receipt another machine would leave.
fn other_platform() -> &'static str {
    if current_platform() == "linux-x86_64" { "macos-arm64" } else { "linux-x86_64" }
}

/// Check `two` names this platform and another: unproven (exit 6) with this platform's receipt alone, proven (exit 0)
/// once the other platform's receipt is beside it.
fn two_platforms(c: &mut Checks, w: &World) {
    let file = format!(
        "[[check]]\nid = \"two\"\nrun = \"cargo test\"\nplatforms = [\"{}\", \"{}\"]\n",
        current_platform(),
        other_platform()
    );
    let repo = new_repo(w, "twentyone-two", &[("jin.toml", &file), ("src/lib.rs", LIB)]);
    let ran = ccjin(w, &repo, &["run"]);
    let one = !only_receipt_id(&repo, "two").is_empty();
    c.check(one, &format!("ccjin run leaves one receipt in validation/jin/two/, saw {}", ran.shown()));
    commit(w, &repo);
    answers(c, w, &repo, 6, "with only this platform's receipt");
    if !one {
        return;
    }
    other_platform_receipt(&repo, "two", other_platform());
    commit(w, &repo);
    answers(c, w, &repo, 0, "with both platforms' receipts");
}

/// `ccjin status` and `ccjin proven HEAD` both exit `want` (0 proven, 6 unproven).
fn answers(c: &mut Checks, w: &World, repo: &Path, want: i32, when: &str) {
    let word = if want == 0 { "proven" } else { "unproven" };
    for args in [&["status"][..], &["proven", "HEAD"]] {
        let ran = ccjin(w, repo, args);
        let verb = format!("ccjin {}", args.join(" "));
        c.check(ran.code == Some(want), &format!("{verb} {when}: exit {want} ({word}), saw {}", ran.shown()));
    }
}

/// Check `away` with no `platforms`, whose only receipt is another platform's, in a fresh clone with no store:
/// `ccjin status` and `ccjin proven HEAD --here` exit 6 (no receipt from this platform), and `ccjin status --anywhere`
/// exits 0 (any platform's proof is enough).
fn here(c: &mut Checks, w: &World) {
    let file = "[[check]]\nid = \"away\"\nrun = \"cargo test\"\n";
    let repo = new_repo(w, "twentyone-here", &[("jin.toml", file), ("src/lib.rs", LIB)]);
    let ran = ccjin(w, &repo, &["run"]);
    let made = repo.join("validation/jin/away").join(format!("{}.json", only_receipt_id(&repo, "away")));
    if !made.is_file() {
        return c.check(false, &format!("ccjin run leaves one receipt in validation/jin/away/, saw {}", ran.shown()));
    }
    other_platform_receipt(&repo, "away", other_platform());
    fs::remove_file(&made).unwrap_or_else(|e| panic!("remove {}: {e}", made.display()));
    commit(w, &repo);
    let clone = w.root.join("twentyone-here-clone");
    git(w, &w.root, &["clone", "-q", &repo.display().to_string(), &clone.display().to_string()]);
    for (args, code, want) in [
        (&["status"][..], 6, "ccjin status with no receipt from this platform: exit 6"),
        (&["proven", "HEAD", "--here"][..], 6, "ccjin proven HEAD --here with no receipt from this platform: exit 6"),
        (&["status", "--anywhere"][..], 0, "ccjin status --anywhere counts another platform's receipt: exit 0"),
    ] {
        let ran = ccjin(w, &clone, args);
        c.check(ran.code == Some(code), &format!("{want}, saw {}", ran.shown()));
    }
}

/// Check `pin` covers src/ only: a second run starts nothing, a new file outside src/ starts nothing, and a new
/// rust-toolchain.toml starts cargo test again.
fn toolchain_pin(c: &mut Checks, w: &World) {
    let file = "[[check]]\nid = \"pin\"\nrun = \"cargo test\"\ncovers = [\"src/\"]\n";
    let repo = new_repo(w, "twentyone-pin", &[("jin.toml", file), ("src/lib.rs", LIB)]);
    let (ran, _) = run_counted(w, &repo);
    c.check(ran.code == Some(0), &format!("ccjin run exits 0 (proven), saw {}", ran.shown()));
    let (ran, started) = run_counted(w, &repo);
    c.check(started == 0, &format!("nothing changed: ccjin run starts no cargo test, saw {started}, {}", ran.shown()));
    write_file(&repo, "notes.txt", "outside the cover\n");
    let (ran, started) = run_counted(w, &repo);
    let want = "a new file outside covers and not a pin: ccjin run starts no cargo test";
    c.check(started == 0, &format!("{want}, saw {started}, {}", ran.shown()));
    write_file(&repo, "rust-toolchain.toml", &format!("[toolchain]\nchannel = \"{}\"\n", active_toolchain()));
    let (ran, started) = run_counted(w, &repo);
    let again = started >= 1 && ran.code == Some(0);
    let want = "a new rust-toolchain.toml: ccjin run starts cargo test again, exit 0";
    c.check(again, &format!("{want}, saw {started} cargo test calls, {}", ran.shown()));
}

/// The toolchain the case's cargo belongs to, from its path `.../toolchains/<name>/bin/cargo`; "stable" when cargo is
/// not in a rustup toolchain folder. The cargo shim runs that cargo by its path and its rustc is next on PATH, so no
/// rustup proxy reads rust-toolchain.toml; naming this toolchain keeps the file true to what runs.
fn active_toolchain() -> String {
    let parts: Vec<String> = Path::new(env!("CARGO")).iter().map(|p| p.to_string_lossy().into_owned()).collect();
    let at = parts.iter().position(|p| p == "toolchains");
    at.and_then(|at| parts.get(at + 1)).cloned().unwrap_or_else(|| "stable".to_string())
}

/// `ccjin run` and how many cargo test calls it started.
fn run_counted(w: &World, repo: &Path) -> (Ran, usize) {
    let before = cargo_runs(w);
    let ran = ccjin(w, repo, &["run"]);
    (ran, cargo_runs(w) - before)
}

/// Saves every file in the folder; empty allowed, as a ccjin that wrote nothing still leaves a commit to ask about.
fn commit(w: &World, repo: &Path) {
    git(w, repo, &["add", "-A"]);
    git(w, repo, &["commit", "-q", "--allow-empty", "-m", "receipts"]);
}
