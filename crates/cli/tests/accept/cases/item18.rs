//! Item 18: a covered file edited while the run goes on gives `broken`, exit 5, and a receipt that answers nothing;
//! a change to a covered file's executable bit alone (on unix), or an uncommitted edit inside a submodule, makes the
//! check run again; a `--sealed` run passes on the hashed code whatever is edited meanwhile.
use std::fs;
use std::path::Path;
use std::process::Child;
use std::time::{Duration, Instant};

use crate::support::{
    cargo_runs, ccjin, git, marks, new_repo, receipt_files, run_case, spawn_ccjin, wait_for_mark, wait_ran, write_file,
    Checks, Json, Ran, World,
};

/// Marks `started`, then sleeps, so the case can edit the folder while the run goes on.
#[cfg(not(windows))]
const CHECK_FILE: &str = r#"[[check]]
id = "slow"
run = ["sh", "-c", "echo started >> \"$CCJIN_ACCEPT_MARK\"; sleep 3; exec cargo test"]
runner = "cargo"
"#;

/// Windows' form, with PowerShell for sh: it exits with cargo's code, as sh's exec does.
#[cfg(windows)]
const CHECK_FILE: &str = r#"[[check]]
id = "slow"
run = ["powershell", "-NoProfile", "-Command", "'started' | Out-File -Append -Encoding ascii $env:CCJIN_ACCEPT_MARK; Start-Sleep -Seconds 3; cargo test; exit $LASTEXITCODE"]
runner = "cargo"
"#;

const LIB: &str = "pub fn one() -> u32 {\n    1\n}\n\n#[test]\nfn t_one() {\n    assert_eq!(one(), 1);\n}\n";

/// LIB with its test made to fail: written into the folder while a sealed run goes on.
const LIB_BROKEN: &str = "pub fn one() -> u32 {\n    2\n}\n\n#[test]\nfn t_one() {\n    assert_eq!(one(), 1);\n}\n";

/// How long ccjin may take from its start to the check's `started` mark.
const START_LIMIT: Duration = Duration::from_secs(120);
/// How long one ccjin call may take in all: a cold build and the check's sleep.
const RUN_LIMIT: Duration = Duration::from_secs(300);

#[test]
#[ignore = "acceptance: make accept"]
fn item_18_edits_during_a_run_mode_bits_submodules_and_sealed_runs() {
    run_case(18, |w, c| {
        let repo = new_repo(w, "eighteen", &[("jin.toml", CHECK_FILE), ("src/lib.rs", LIB)]);
        edited_during_run(w, c, &repo);
        #[cfg(unix)]
        exec_bit(w, c, &repo);
        submodule_edit(w, c, &repo);
        sealed_run(w, c, &repo);
    });
}

/// (a) src/lib.rs edited during the sleep: broken, exit 5, one receipt saying so; with the edit undone, the next
/// ccjin run runs the check (the broken receipt does not answer) and proves it.
fn edited_during_run(w: &World, c: &mut Checks, repo: &Path) {
    let ran = run_while(w, c, repo, &["run"], || write_file(repo, "src/lib.rs", &format!("{LIB}// mid-run\n")));
    c.check(
        ran.code == Some(5) && ran.stdout.contains("broken"),
        &format!("(a) an edit during the run gives exit 5, broken, saw {}", ran.shown()),
    );
    let files = receipt_files(repo, "slow");
    let verdict = files.first().map(|file| receipt_verdict(file));
    let want = "(a) one receipt in validation/jin/slow whose outcome.verdict is \"broken\"";
    c.check(
        files.len() == 1 && verdict.as_ref().is_some_and(|v| v.as_deref() == Ok("broken")),
        &format!("{want}, saw {files:?}, verdict {verdict:?}"),
    );
    write_file(repo, "src/lib.rs", LIB);
    reruns(w, c, repo, "(a) ccjin run after the broken run, the edit undone");
}

/// The receipt's `outcome.verdict` (spec s7); Err says why there is none: unreadable, not JSON, or no such string.
fn receipt_verdict(file: &Path) -> Result<String, String> {
    let text = fs::read_to_string(file).map_err(|e| format!("cannot read {}: {e}", file.display()))?;
    let json = Json::parse(&text).map_err(|e| format!("{} is not JSON: {e}", file.display()))?;
    json.get("outcome")
        .and_then(|outcome| outcome.get("verdict"))
        .and_then(Json::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("{} has no outcome.verdict string", file.display()))
}

/// (b) chmod +x src/lib.rs and nothing else: the check runs again. Unix alone: other systems keep no exec bit.
#[cfg(unix)]
fn exec_bit(w: &World, c: &mut Checks, repo: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let lib = repo.join("src/lib.rs");
    let set_mode = |mode| fs::set_permissions(&lib, fs::Permissions::from_mode(mode));
    set_mode(0o755).unwrap_or_else(|e| panic!("chmod +x {}: {e}", lib.display()));
    reruns(w, c, repo, "(b) ccjin run after chmod +x src/lib.rs alone");
    set_mode(0o644).unwrap_or_else(|e| panic!("chmod -x {}: {e}", lib.display()));
}

/// (c) A submodule added and committed, the check proven with it; an uncommitted edit inside it: the check runs again.
fn submodule_edit(w: &World, c: &mut Checks, repo: &Path) {
    let origin = new_repo(w, "eighteen-sub", &[("src/lib.rs", "pub fn sub() {}\n"), ("data.txt", "one\n")]);
    let origin = origin.to_string_lossy();
    git(w, repo, &["-c", "protocol.file.allow=always", "submodule", "add", "-q", &origin, "sub"]);
    git(w, repo, &["commit", "-q", "-m", "add sub"]);
    let ran = ccjin(w, repo, &["run"]);
    c.check(ran.code == Some(0), &format!("(c) ccjin run with the submodule exits 0, saw {}", ran.shown()));
    write_file(repo, "sub/data.txt", "two\n");
    reruns(w, c, repo, "(c) ccjin run after an uncommitted edit inside the submodule");
    write_file(repo, "sub/data.txt", "one\n");
}

/// (d) New code (so no receipt answers), then ccjin run --sealed with the test broken in the folder during the sleep:
/// the run is of the hashed code, so it is proven.
fn sealed_run(w: &World, c: &mut Checks, repo: &Path) {
    let lib = format!("{LIB}// sealed part\n");
    write_file(repo, "src/lib.rs", &lib);
    let ran = run_while(w, c, repo, &["run", "--sealed"], || write_file(repo, "src/lib.rs", LIB_BROKEN));
    c.check(
        ran.code == Some(0) && ran.stdout.split_whitespace().any(|w| w == "proven"),
        &format!("(d) ccjin run --sealed, the test broken in the folder meanwhile: exit 0, proven, saw {}", ran.shown()),
    );
    write_file(repo, "src/lib.rs", &lib);
}

/// One ccjin run starts one cargo test and exits 0.
fn reruns(w: &World, c: &mut Checks, repo: &Path, what: &str) {
    let before = cargo_runs(w);
    let ran = ccjin(w, repo, &["run"]);
    let runs = cargo_runs(w) - before;
    c.check(
        runs == 1 && ran.code == Some(0),
        &format!("{what}: one cargo test and exit 0, saw {runs} runs, {}", ran.shown()),
    );
}

/// Starts ccjin with `args`, waits for the check's next `started` mark, runs `edit`, then waits for ccjin. A ccjin that
/// exits or stalls before the mark is a failed check, and `edit` is not run.
fn run_while(w: &World, c: &mut Checks, repo: &Path, args: &[&str], edit: impl FnOnce()) -> Ran {
    let count = marks(w).lines().filter(|l| *l == "started").count() + 1;
    let mut child = spawn_ccjin(w, repo, args);
    let started = started(w, &mut child, count);
    let limit = START_LIMIT.as_secs();
    let want = format!("ccjin {} reaches the check's started mark", args.join(" "));
    c.check(started, &format!("{want} before it exits or {limit} s pass"));
    if started {
        edit();
    }
    wait_ran(child, RUN_LIMIT)
}

/// Waits for `count` `started` marks; false once ccjin has exited or START_LIMIT passed without them.
fn started(w: &World, child: &mut Child, count: usize) -> bool {
    let begun = Instant::now();
    while begun.elapsed() < START_LIMIT {
        if wait_for_mark(w, "started", count, Duration::from_millis(200)) {
            return true;
        }
        if !matches!(child.try_wait(), Ok(None)) {
            return wait_for_mark(w, "started", count, Duration::ZERO);
        }
    }
    false
}
