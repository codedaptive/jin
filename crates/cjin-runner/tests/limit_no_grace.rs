// codechi:test zit
#![cfg(unix)]

use std::{fs, process::{Command, Stdio}, time::{Duration, Instant}};

#[test]
fn own_limit_kills_the_untraced_family_without_term() {
    let dir = tempfile::tempdir().unwrap();
    let mut command = procio::Cmd::new("/bin/sh");
    command.args = ["-c", "trap ': > term' TERM; sh -c 'trap \"\" TERM; while :; do sleep 1; done' & echo $$ > child; echo $! > grandchild; while :; do wait; done"].map(Into::into).into();
    command.cwd = Some(dir.path().into());
    let (mut child, mut family) = cjin_runner::held_spawn(procio::command_for(&command, None, &[], false)
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())).unwrap();
    let waited = cjin_runner::wait_watched(&mut child, &mut family, Instant::now() + Duration::from_secs(2)).unwrap();
    assert_eq!(waited, cjin_runner::Waited::Limit);
    assert!(!dir.path().join("term").exists(), "own limit sent TERM");
    for name in ["child", "grandchild"] {
        let pid = fs::read_to_string(dir.path().join(name)).unwrap();
        let status = Command::new("/bin/ps").args(["-o", "stat=", "-p", pid.trim()]).output().unwrap();
        let state = String::from_utf8_lossy(&status.stdout);
        assert!(!status.status.success() || state.trim().is_empty() || state.trim().starts_with('Z') || state.contains('E'), "pid {pid} still runs: {state}");
    }
}
