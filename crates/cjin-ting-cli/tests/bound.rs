// codechi:test zit
mod common;

use cjin_ting::{NotReady, StopKind, Ting, TingError};
use cjin_ting_cli::CliTing;
#[cfg(unix)]
use common::{alive, gone, script};
#[cfg(unix)]
use std::time::Duration;
use std::time::Instant;

#[cfg(unix)]
#[test]
fn r61_a_ting_call_that_never_reads_its_input_ends_at_the_bound() {
    let dir = tempfile::tempdir().unwrap();
    let ting = CliTing::new(script(dir.path(), "exec sleep 30"), dir.path()).with_deadline(Some(Instant::now() + Duration::from_secs(1)));
    let changed: Vec<String> = (0..20_000).map(|n| format!("crates/some-crate/src/a/rather/long/path/to/file_{n}.rs")).collect();
    let answer = ting.reach(&changed);
    assert_eq!(answer, Err(TingError::NotReady(NotReady::Stopped(StopKind::Bound, common::BOUND.into(), None))));
}

#[cfg(unix)]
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

#[cfg(unix)]
#[test]
fn a_ting_call_that_leaves_its_output_open_does_not_hold_jin() {
    let dir = tempfile::tempdir().unwrap();
    let pid = dir.path().join("pid");
    let body = format!("cat > /dev/null\nsleep 30 &\necho $! > {}\necho '{{\"changedFiles\": [], \"affectedTests\": []}}'", pid.display());
    let program = script(dir.path(), &body);
    let ting = CliTing::new(program.clone(), dir.path());
    let _ = ting.reach(&["a.rs".to_string()]);
    let pid = std::fs::read_to_string(&pid).unwrap();
    assert_eq!(
        cjin_runner::take_held_open_line(),
        Some(format!(
            "{} exited with its output held open by a process it left (sleep, pid {}); what came later was not read",
            program.display(), pid.trim()
        ))
    );
    let still_open = alive(pid.trim());
    let stopped = std::process::Command::new("kill").arg(pid.trim()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().unwrap();
    assert!(still_open, "process {} that held ccting's output had already ended", pid.trim());
    assert!(stopped.success(), "could not clean up process {}", pid.trim());
}

#[test]
fn r61_no_ting_call_is_started_once_the_bound_has_passed() {
    let dir = tempfile::tempdir().unwrap();
    let ting = CliTing::new(dir.path().join("absent-ccting"), dir.path()).with_deadline(Some(Instant::now()));
    let answer = ting.reach(&["a.rs".to_string()]);
    assert_eq!(answer, Err(TingError::NotReady(NotReady::Stopped(StopKind::Bound, common::BOUND.into(), None))), "a call was started past the bound");
}

#[test]
fn bound_cut_has_one_not_ready_shape_across_ting_calls() {
    let mut failures = Vec::new();
    for name in ["check_fresh", "test_files", "reach"] {
        let dir = tempfile::tempdir().unwrap();
        let ting = CliTing::new(dir.path().join("absent-ccting"), dir.path()).with_deadline(Some(Instant::now()));
        let left_out = Default::default();
        let expected = NotReady::Stopped(StopKind::Bound, common::BOUND.into(), None);
        let ready = ting.await_ready(Instant::now(), &left_out);
        let answer = match name {
            "check_fresh" => ting.check_fresh(Instant::now(), &left_out),
            "test_files" => ting.test_files(&left_out).map(|_| ()),
            _ => ting.reach(&["a.rs".to_string()]).map(|_| ()),
        };
        if ready != Err(expected.clone()) || answer != Err(TingError::NotReady(expected.clone())) {
            failures.push(format!("{name}: await_ready {ready:?}, answer {answer:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[cfg(unix)]
#[test]
fn later_question_is_cut_at_its_bound() {
    let dir = tempfile::tempdir().unwrap();
    let ting = CliTing::new(script(dir.path(), "exec sleep 30"), dir.path())
        .with_question_bound(Duration::from_secs(1));
    assert_eq!(ting.reach(&["a.rs".into()]), Err(TingError::NotReady(NotReady::Silent(1))));
}

#[cfg(unix)]
#[test]
fn declared_all_and_mentioned_all_stop_at_their_end_not_the_question_bound() {
    let mut failures = Vec::new();
    for name in ["declared_all", "mentioned_all"] {
        let dir = tempfile::tempdir().unwrap();
        let pid = dir.path().join("pid");
        let ended = dir.path().join("ended");
        let program = script(dir.path(), &format!(
            "echo $$ > {pid:?}\nsleep 30\ntouch {ended:?}\necho '{{\"pattern\":\"overlay\",\"filesSearched\":1,\"totalHits\":0,\"groups\":[],\"truncated\":{{\"files\":0,\"hits\":0}}}}'"
        ));
        let ting = CliTing::new(program, dir.path()).with_question_bound(Duration::from_secs(60));
        let end = Instant::now() + Duration::from_secs(1);
        let names = ["overlay".to_string()];
        let answer = match name {
            "declared_all" => ting.declared_all(&names, "", end).map(|_| ()),
            _ => ting.mentioned_all(&names, "", end).map(|_| ()),
        };
        let pid = std::fs::read_to_string(pid);
        let stopped = pid.as_ref().is_ok_and(|pid| gone(pid.trim()));
        let finished = ended.exists();
        if answer != Err(TingError::NotReady(NotReady::Silent(1))) || !stopped || finished {
            failures.push(format!("{name}: answer {answer:?}, pid {pid:?}, stopped {stopped}, ended {finished}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[cfg(unix)]
#[test]
fn declared_all_ending_with_within_is_its_own_limit_and_only_past_it_is_cut() {
    let mut failures = Vec::new();
    for (name, after, expected) in [
        ("own end at the same moment as --within", Duration::ZERO, TingError::NotReady(NotReady::Silent(1))),
        ("own end after --within", Duration::from_secs(1), TingError::NotReady(NotReady::Stopped(StopKind::Bound, common::BOUND.into(), None))),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let within = Instant::now() + Duration::from_secs(1);
        let ting = CliTing::new(script(dir.path(), "exec sleep 30"), dir.path()).with_deadline(Some(within));
        let answer = ting.declared_all(&["overlay".to_string()], "", within + after).map(|_| ());
        if answer != Err(expected.clone()) {
            failures.push(format!("{name}: expected {expected:?}, got {answer:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[cfg(unix)]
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
