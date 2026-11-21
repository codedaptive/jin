use std::process::{Command, Stdio};
use std::time::Duration;

use super::wait_ran;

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
    let ran = wait_ran(spawn(&["sh", "-c", "echo a; echo b >&2; exit 3"]), Duration::from_secs(30));
    assert_eq!(ran.code, Some(3));
    assert_eq!(ran.stdout, "a\n");
    assert_eq!(ran.stderr, "b\n");
}

#[test]
#[ignore = "acceptance: make accept"]
fn a_child_past_the_limit_is_killed_with_no_code() {
    let ran = wait_ran(spawn(&["sleep", "30"]), Duration::from_secs(1));
    assert_eq!(ran.code, None);
}
