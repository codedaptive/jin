use std::process::{Command, Stdio};
use std::time::Duration;

use super::wait_ran;

/// A child that prints a to stdout and b to stderr and exits 3, and the line end it prints; and a child that sleeps
/// 30 s. Windows has no sh or sleep program: cmd and PowerShell do the same there.
#[cfg(not(windows))]
const EXIT_3: (&[&str], &str) = (&["sh", "-c", "echo a; echo b >&2; exit 3"], "\n");
#[cfg(windows)]
const EXIT_3: (&[&str], &str) = (&["cmd", "/C", "echo a& echo b>&2& exit 3"], "\r\n");
#[cfg(not(windows))]
const SLEEP_30: &[&str] = &["sleep", "30"];
#[cfg(windows)]
const SLEEP_30: &[&str] = &["powershell", "-NoProfile", "-Command", "Start-Sleep -Seconds 30"];

fn spawn(args: &[&str]) -> std::process::Child {
    Command::new(args[0])
        .args(&args[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

#[test]
#[ignore = "acceptance: make accept"]
fn a_finished_child_gives_its_code_and_output() {
    let (args, nl) = EXIT_3;
    let ran = wait_ran(spawn(args), Duration::from_secs(30));
    assert_eq!(ran.code, Some(3));
    assert_eq!(ran.stdout, format!("a{nl}"));
    assert_eq!(ran.stderr, format!("b{nl}"));
}

#[test]
#[ignore = "acceptance: make accept"]
fn a_child_past_the_limit_is_killed_with_no_code() {
    let ran = wait_ran(spawn(SLEEP_30), Duration::from_secs(1));
    assert_eq!(ran.code, None);
}
