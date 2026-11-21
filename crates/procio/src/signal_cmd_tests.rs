use std::ffi::OsString;
use std::num::NonZeroU32;
use std::time::Duration;

use crate::signal::Signal;
use crate::signal_cmd::signal_cmd;
use crate::Cmd;

fn expected(args: [&str; 2]) -> Cmd {
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    Cmd { args, timeout: Some(Duration::from_secs(10)), ..Cmd::new("kill") }
}

#[test]
fn term_and_kill_go_to_one_pid() {
    let pid = NonZeroU32::new(4242).unwrap();
    assert_eq!(signal_cmd(pid, Signal::Term), expected(["-TERM", "4242"]));
    assert_eq!(signal_cmd(pid, Signal::Kill), expected(["-KILL", "4242"]));
}
