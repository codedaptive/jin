// codechi:test zit
use std::io;

use super::spawn_traced::spawn_traced;
use super::traced_start::TracedStart;
use crate::{Cmd, RunSpec};

#[test]
fn spawn_traced_returns_the_child_and_refusal_read_error() {
    let log = std::env::temp_dir().join(format!("procio-spawn-traced-unread-{}.log", std::process::id()));
    let cmd = Cmd { args: vec!["-c".into(), "exit 7".into()], ..Cmd::new("/bin/sh") };
    let spec = RunSpec::new(cmd, log.clone());
    let (mut child, error) = match spawn_traced(&spec, None, &[], |_| Err(io::ErrorKind::BrokenPipe.into())) {
        Ok(TracedStart::Unread(child, error)) => (child, Some(error)),
        Ok(TracedStart::Traced(child) | TracedStart::Forbidden(child)) => (child, None),
        Err(_) => {
            let _ = std::fs::remove_file(log);
            panic!("spawn_traced did not start a child");
        }
    };
    let _ = child.kill();
    child.wait().unwrap();
    std::fs::remove_file(log).unwrap();
    match error {
        Some(error) => assert_eq!(error.kind(), io::ErrorKind::BrokenPipe),
        None => panic!("spawn_traced did not report an unread refusal pipe"),
    }
}
