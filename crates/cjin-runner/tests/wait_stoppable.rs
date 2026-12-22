// codechi:test zit
#![cfg(unix)]

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn alive(pid: &str) -> bool {
    Command::new("kill").args(["-0", pid.trim()]).status().is_ok_and(|s| s.success())
}

#[test]
fn wait_stoppable_ends_an_orphan_that_left_the_process_group() {
    let dir = tempfile::tempdir().unwrap();
    let pidfile = dir.path().join("pid");
    let perl = r#"my $pid = fork(); die "fork failed" unless defined $pid; if ($pid) { sleep 1; exit; } POSIX::setsid(); open(my $f, '>', $ARGV[0]) or die $!; print $f $$; close($f); sleep 30;"#;
    let script = format!("/usr/bin/perl -MPOSIX -e '{}' \"$1\" & sleep 30", perl.replace('\'', "'\\''"));
    let mut command = procio::Cmd::new("sh");
    command.args = vec!["-c".into(), script.into(), "sh".into(), (&pidfile).into()];
    let (mut child, mut family) = cjin_runner::held_spawn(procio::command_for(&command, None, &[], false)
        .stdin(Stdio::null()).stdout(Stdio::null())).unwrap();
    let result = family.wait(&mut child, Some(Instant::now() + Duration::from_secs(3)));
    let child_gone = child.try_wait().unwrap().is_some();
    if !child_gone {
        let _ = child.kill();
        let _ = child.wait();
    }
    let pid = std::fs::read_to_string(&pidfile).unwrap();
    let mut gone = false;
    for _ in 0..100 {
        if !alive(&pid) {
            gone = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    if !gone {
        let _ = Command::new("kill").args(["-9", pid.trim()]).status();
    }
    assert_eq!(result, Ok(cjin_runner::WaitEnd::Deadline));
    assert!(child_gone, "the child outlived the deadline");
    assert!(gone, "orphaned process {} outlived the deadline", pid.trim());
}
