// codechi:test zit
//! Ruling 61 on a Ting call: at the invocation's bound a call is stopped with every process it started, and writing
//! the changed files to it never holds Jin past the bound. Each case runs a stand-in `ccting` script.
use cjin_ting::{NotReady, Ting, TingError};
use cjin_ting_cli::CliTing;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::{Duration, Instant};

fn script(dir: &Path, body: &str) -> std::path::PathBuf {
    let path = dir.join("ccting");
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

fn alive(pid: &str) -> bool {
    std::process::Command::new("kill").args(["-0", pid]).status().is_ok_and(|s| s.success())
}

#[test]
fn r61_a_ting_call_that_never_reads_its_input_ends_at_the_bound() {
    let dir = tempfile::tempdir().unwrap();
    let ting = CliTing::new(script(dir.path(), "exec sleep 30"), dir.path()).with_deadline(Some(Instant::now() + Duration::from_secs(1)));
    let changed: Vec<String> = (0..20_000).map(|n| format!("crates/some-crate/src/a/rather/long/path/to/file_{n}.rs")).collect();
    let started = Instant::now();
    let answer = ting.reach(&changed);
    assert!(started.elapsed() < Duration::from_secs(10), "the call held Jin {:?} past a 1 s bound", started.elapsed());
    assert!(answer.is_err_and(|e| e.to_string().contains("was stopped at the bound")));
}

#[test]
fn r61_a_ting_call_stopped_at_the_bound_takes_every_process_it_started_with_it() {
    let dir = tempfile::tempdir().unwrap();
    let pid = dir.path().join("pid");
    let ting = CliTing::new(script(dir.path(), &format!("sleep 30 &\necho $! > {}\nwait", pid.display())), dir.path())
        .with_deadline(Some(Instant::now() + Duration::from_secs(1)));
    assert!(ting.reach(&["a.rs".to_string()]).is_err());
    let pid = std::fs::read_to_string(&pid).unwrap();
    let mut gone = false;
    for _ in 0..100 {
        if !alive(pid.trim()) {
            gone = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(gone, "process {} that the call started outlived the bound", pid.trim());
}

#[test]
fn a_ting_call_that_leaves_its_output_open_does_not_hold_jin() {
    let dir = tempfile::tempdir().unwrap();
    let pid = dir.path().join("pid");
    let body = format!("cat > /dev/null\nsleep 30 &\necho $! > {}\necho '{{\"changedFiles\": [], \"affectedTests\": []}}'", pid.display());
    let program = script(dir.path(), &body);
    let ting = CliTing::new(program.clone(), dir.path());
    let started = Instant::now();
    let _ = ting.reach(&["a.rs".to_string()]);
    let held = started.elapsed();
    let pid = std::fs::read_to_string(&pid).unwrap();
    assert_eq!(
        cjin_runner::take_held_open_line(),
        Some(format!(
            "{} exited with its output held open by a process it left (sleep, pid {}); what came later was not read",
            program.display(), pid.trim()
        ))
    );
    let still_open = alive(pid.trim());
    let stopped = std::process::Command::new("kill").arg(pid.trim()).status().unwrap();
    assert!(still_open, "process {} that held ccting's output had already ended", pid.trim());
    assert!(stopped.success(), "could not clean up process {}", pid.trim());
    assert!(held < Duration::from_secs(10), "the call held Jin {held:?} after ccting ended");
}

/// Ruling 61, k13 review: once the invocation's bound has passed no Ting call is started at all. The stand-in here
/// does not exist, so a call that is started says the program is missing; one that is not says it was stopped at the
/// bound.
#[test]
fn r61_no_ting_call_is_started_once_the_bound_has_passed() {
    let dir = tempfile::tempdir().unwrap();
    let ting = CliTing::new(dir.path().join("absent-ccting"), dir.path()).with_deadline(Some(Instant::now()));
    let answer = ting.reach(&["a.rs".to_string()]);
    assert!(answer.as_ref().is_err_and(|e| e.to_string().contains("was stopped at the bound")), "a call was started past the bound: {answer:?}");
}

#[test]
fn later_question_is_cut_at_its_bound() {
    let dir = tempfile::tempdir().unwrap();
    let ting = CliTing::new(script(dir.path(), "exec sleep 30"), dir.path())
        .with_question_bound(Duration::from_secs(1));
    assert_eq!(ting.reach(&["a.rs".into()]), Err(TingError::NotReady(NotReady::Silent(1))));
}

#[test]
fn dependents_shares_one_bound_across_globs() {
    let dir = tempfile::tempdir().unwrap();
    let ting = CliTing::new(script(dir.path(), r#"
sleep 0.6
cat >/dev/null
echo '{"affectedTests":[],"completeness":{"complete":true,"reasons":[]}}'
"#), dir.path()).with_question_bound(Duration::from_secs(1));
    let among: Vec<String> = (0..4000).map(|n| format!("src/{n:04}/a-rather-long-directory-name/file.rs")).collect();
    assert_eq!(ting.dependents(&["a.rs".into()], &among), Err(TingError::NotReady(NotReady::Silent(1))));
}
