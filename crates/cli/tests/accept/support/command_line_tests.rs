use std::process::{Command, Stdio};

use super::command_line;

/// A child that sleeps for 30 s, and the text its command line holds.
#[cfg(not(windows))]
const SLEEPER: (&str, &[&str], &str) = ("sleep", &["30"], "sleep 30");
#[cfg(windows)]
const SLEEPER: (&str, &[&str], &str) =
    ("powershell", &["-NoProfile", "-Command", "Start-Sleep -Seconds 30"], "Start-Sleep -Seconds 30");

#[test]
#[ignore = "acceptance: make accept"]
fn a_live_process_has_its_command_line_and_a_gone_one_none() {
    let (program, args, text) = SLEEPER;
    let mut child = Command::new(program).args(args).stdout(Stdio::null()).spawn().unwrap();
    let pid = child.id().to_string();
    let live = command_line(&pid);
    let _ = child.kill();
    let _ = child.wait();

    assert!(live.contains(text), "live {pid}: want {text:?} in {live:?}");
    assert_eq!(command_line(&pid), "", "{pid} after it was killed and waited for");
    assert_eq!(command_line("not-a-pid"), "");
}
