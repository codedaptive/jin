// codechi:test zit
#![cfg(unix)]

use scratch_procs::{end_owned, isolated, running_under, StateTemp};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

fn start(folder: &Path) -> i32 {
    let output = Command::new("sh")
        .args(["-c", "(trap \"\" TERM; exec sleep 300) >/dev/null 2>&1 & echo $!"])
        .current_dir(folder)
        .output()
        .unwrap();
    assert!(output.status.success());
    std::str::from_utf8(&output.stdout).unwrap().trim().parse().unwrap()
}

fn alive(pid: i32) -> bool {
    Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap()
        .success()
}

fn assert_gone(pid: i32) {
    let deadline = Instant::now() + Duration::from_secs(2);
    while alive(pid) && Instant::now() < deadline {
        sleep(Duration::from_millis(50));
    }
    assert!(!alive(pid), "process {pid} is still alive");
}

fn wait_for_owned(st: &StateTemp, pid: i32) -> Vec<i32> {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let pids = running_under(st.path(), &st.state_dir()).unwrap();
        if pids.contains(&pid) {
            return pids;
        }
        assert!(Instant::now() < deadline, "process {pid} was not discovered");
        sleep(Duration::from_millis(50));
    }
}

struct SiblingGuard<'a> {
    own: &'a Path,
    sibling: PathBuf,
}

impl Drop for SiblingGuard<'_> {
    fn drop(&mut self) {
        let _ = end_owned(self.own, &self.sibling);
    }
}

#[test]
fn stop_daemon_asks_daemon_stop_then_daemon() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("ting");
    let record = dir.path().join("calls");
    let quoted_record = record.to_string_lossy().replace('\'', "'\\''");
    std::fs::write(&script, format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{quoted_record}'\nexit 0\n")).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();

    scratch_procs::stop_daemon(|| Command::new(&script), dir.path());

    let calls = std::fs::read_to_string(record).unwrap();
    assert_eq!(calls.lines().collect::<Vec<_>>(), ["daemon --stop", "daemon"]);
}

#[test]
fn state_folder_is_canonical_unique_and_isolated() {
    let st = StateTemp::new(tempfile::tempdir().unwrap());
    let folder = st.state_dir();
    assert!(folder.is_absolute());
    assert_eq!(folder, plain_path::canonical(&folder, |_| false).unwrap());
    assert_eq!(folder, st.path().join("ting"));
    assert_eq!(folder, st.state_dir());
    assert!(folder.is_dir());
    let other = StateTemp::new(tempfile::tempdir().unwrap());
    assert_ne!(folder, other.state_dir());
    assert!(isolated(st.path(), &folder, Path::new("/Users/claude/.local/state/ccting")));
}

#[test]
fn end_owned_ends_only_owned_processes_and_refuses_own_folder() {
    let st = StateTemp::new(tempfile::tempdir().unwrap());
    let sibling = st.path().join("ting-other");
    std::fs::create_dir(&sibling).unwrap();
    let _guard = SiblingGuard { own: st.path(), sibling: sibling.clone() };
    let first = start(&st.state_dir());
    let second = start(&sibling);
    assert!(!wait_for_owned(&st, first).contains(&second));
    assert_eq!(end_owned(st.path(), &st.state_dir()), Ok(1));
    assert_gone(first);
    assert!(alive(second), "sibling process {second} was ended");
    assert_eq!(end_owned(st.path(), &sibling), Ok(1));
    assert_gone(second);
    assert!(end_owned(st.path(), st.path()).is_err());
}

#[test]
fn state_temp_drop_ends_process_before_removing_folder() {
    let st = StateTemp::new(tempfile::tempdir().unwrap());
    let path = st.path().to_owned();
    let pid = start(&st.state_dir());
    wait_for_owned(&st, pid);
    drop(st);
    assert_gone(pid);
    assert!(!path.exists());
}
