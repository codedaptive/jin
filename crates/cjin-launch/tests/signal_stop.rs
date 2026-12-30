// codechi:test zit
#![cfg(unix)]
use cjin_cases::{TestCase, TestKind};
use cjin_launch::Launch;
use cjin_report::Report;
use cjin_rows::{Row, WT};
use cjin_runner::{run_bounded, told_to_stop, Ending, RunError, RunFault, StopKind, TestRun};
use cjin_store::{Observations, RegistrationIndex};
use std::{fs, process::Command, sync::Mutex, thread, time::{Duration, Instant}};
use store_memory::Memory;

#[path = "support/newest_read.rs"]
mod newest_read;
use newest_read::newest_read;
#[path = "support/files_of.rs"]
mod files_of;
use files_of::files_of;

#[test]
fn launch_keeps_finished_results_and_stops_the_running_tree() {
    let dir = std::env::temp_dir().join(format!("jin-launch-stop-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let child = dir.join("child");
    let grandchild = dir.join("grandchild");
    let paths = [child.clone(), grandchild.clone()];
    let stopper = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(15);
        while !paths.iter().all(|p| fs::read_to_string(p).is_ok_and(|s| !s.trim().is_empty())) {
            assert!(Instant::now() < deadline, "processes did not start");
            thread::sleep(Duration::from_millis(10));
        }
        let requested = Instant::now();
        cjin_runner::request_stop();
        requested
    });
    let cases: Vec<_> = ["first", "second", "third"].into_iter().map(|id| (
        TestCase { id: id.into(), runner: "p".into(), kind: TestKind::Pytest { node: id.into() } },
        vec!["new test".into()],
    )).collect();
    let db = Memory::default();
    let mut report = Report::default();
    let mut launch = Launch::default();
    let launched = Mutex::new(Vec::new());
    launch.files = files_of(&cases);
    let result = launch.run(&db, &db, "host", &cases, &mut report, 1, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |unit| {
        let id = &unit[0].id;
        launched.lock().unwrap().push(id.clone());
        if id == "second" {
            let ended = run_bounded(&procio::Cmd {
                cwd: Some(dir.clone()),
                args: vec!["-c".into(), "sleep 60 & echo $$ > child; echo $! > grandchild; wait".into()],
                ..procio::Cmd::new("/bin/sh")
            }).unwrap();
            if let Some(stop) = ended.stop {
                assert_eq!(stop, StopKind::Ended);
                return Err(RunError::from(Ending::Bounded { message: told_to_stop(id), stop }).with_kept(vec![None]));
            }
        }
        Ok(vec![TestRun {
            started: std::time::UNIX_EPOCH, started_monotonic: Instant::now(),
            ended_at: std::time::UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(), build_records: Default::default(),
            reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
            duration_ms: Some(1), file_duration_ms: None, leftovers: vec![], rows: vec![Row::new(WT, id, "h")], group: None,
            untracked: vec![], fault: None }])
    });
    let requested = stopper.join().unwrap();
    assert!(requested.elapsed() < Duration::from_secs(10));
    assert!(matches!(result, Err(RunFault::Stopped(StopKind::Ended, _))), "{result:?}");
    assert_eq!(*launched.lock().unwrap(), ["first", "second"]);
    assert_eq!(launch.stopped, 1);
    assert_eq!(report.pending.iter().map(|(case, _)| case.id.as_str()).collect::<Vec<_>>(), ["second", "third"]);
    let ids: Vec<String> = cases.iter().map(|(case, _)| case.id.clone()).collect();
    let index = db.registrations_of(&ids).unwrap().latest_key;
    let observations = db.observations_of(&ids).unwrap();
    assert_eq!(index.len(), 1);
    assert_eq!(observations.len(), 1);
    let cjin_store::Newest::Usable(key) = &index["first"] else { panic!("first: newest unusable") };
    assert_eq!(newest_read("first", &observations[&("first".to_string(), key.clone())]).outcome, "pass");
    for path in [child, grandchild] {
        let pid = fs::read_to_string(path).unwrap();
        let status = Command::new("/bin/ps").args(["-o", "stat=", "-p", pid.trim()]).output().unwrap();
        let state = String::from_utf8_lossy(&status.stdout);
        let state = state.trim();
        assert!(!status.status.success() || state.is_empty() || state.starts_with('Z') || state.contains('E'), "pid {pid} still runs: {state}");
    }
    fs::remove_dir_all(dir).unwrap();
}
