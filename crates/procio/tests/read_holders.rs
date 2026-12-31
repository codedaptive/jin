// codechi:test zit
#![cfg(any(target_os = "linux", target_os = "macos"))]
use std::os::fd::AsRawFd;
use std::process::{Command, Stdio};

#[test]
fn read_holders_names_the_process_holding_a_pipe_by_pid() {
    let mut child = Command::new("sleep").arg("30").stdin(Stdio::null()).stdout(Stdio::piped()).spawn().unwrap();
    let ours = child.stdout.take().unwrap();
    let pipe = procio::pipe_id(ours.as_raw_fd()).unwrap();
    let holding = procio::read_holders(&[pipe]);
    let none = procio::read_holders(&[]);
    child.kill().unwrap();
    child.wait().unwrap();
    let after = procio::read_holders(&[pipe]);
    assert_eq!(holding, [procio::Holder { pid: child.id(), program: "sleep".into() }]);
    assert_eq!(none, []);
    assert_eq!(after, []);
}
