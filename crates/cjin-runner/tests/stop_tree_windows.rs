// codechi:test zit
#![cfg(windows)]

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn alive(pid: u32) -> bool {
    let output = Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/NH", "/FO", "CSV"])
        .output()
        .unwrap();
    assert!(output.status.success(), "tasklist failed for {pid}");
    String::from_utf8_lossy(&output.stdout).contains(&format!("\"{pid}\""))
}

#[derive(Clone, Copy)]
enum StopCase {
    FamilyStop,
    AtLimit,
    Orphan,
}

fn grandchild_script(pid_file: &std::path::Path) -> String {
    let path = pid_file.to_string_lossy().replace('\'', "''");
    format!(
        "$p = Start-Process -PassThru -WindowStyle Hidden -FilePath ping -ArgumentList '-n','120','127.0.0.1'; \
         Set-Content -LiteralPath '{path}.tmp' -Value $p.Id; \
         Move-Item -LiteralPath '{path}.tmp' -Destination '{path}'"
    )
}

fn powershell(script: &str) -> (std::process::Child, cjin_runner::Family) {
    let mut command = Command::new("powershell");
    command.args(["-NoProfile", "-NonInteractive", "-Command", script]).stdout(Stdio::null()).stderr(Stdio::null());
    cjin_runner::held_spawn(&mut command).unwrap()
}

#[test]
fn a_normal_end_leaves_what_the_call_left() {
    let dir = tempfile::tempdir().unwrap();
    let pid_file = dir.path().join("pid");
    let (mut child, mut family) = powershell(&grandchild_script(&pid_file));
    let end = family.wait(&mut child, Some(Instant::now() + Duration::from_secs(20))).unwrap();
    assert!(matches!(end, cjin_runner::WaitEnd::Exited(_)), "{end:?}");
    drop(family);
    let pid: u32 = std::fs::read_to_string(&pid_file).unwrap().trim().parse().unwrap();
    std::thread::sleep(Duration::from_secs(2));
    assert!(alive(pid), "grandchild {pid} died after a normal end");
    assert!(Command::new("taskkill").args(["/F", "/PID", &pid.to_string()]).output().unwrap().status.success());
}

fn stopped_tree(case: StopCase) {
    let dir = tempfile::tempdir().unwrap();
    let pid_file = dir.path().join("pid");
    let ready_file = dir.path().join("ready");
    let grandchild_script = grandchild_script(&pid_file);
    let script = match case {
        StopCase::Orphan => {
            let encoded_script = grandchild_script.replace('\'', "''");
            let ready = ready_file.to_string_lossy().replace('\'', "''");
            format!(
                "$encoded = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes('{encoded_script}')); \
                 $i = Start-Process -PassThru -WindowStyle Hidden -FilePath powershell -ArgumentList '-NoProfile','-NonInteractive','-EncodedCommand',$encoded; \
                 $i.WaitForExit(); \
                 Set-Content -LiteralPath '{ready}.tmp' -Value 'ready'; \
                 Move-Item -LiteralPath '{ready}.tmp' -Destination '{ready}'; Start-Sleep 120"
            )
        }
        _ => format!("{grandchild_script}; Start-Sleep 120"),
    };
    let (mut child, mut family) = powershell(&script);
    let child_pid = child.id();

    if matches!(case, StopCase::Orphan) {
        assert_eq!(
            family.wait(&mut child, Some(Instant::now() + Duration::from_secs(20))).unwrap(),
            cjin_runner::WaitEnd::Deadline,
        );
        assert!(ready_file.exists(), "the intermediate did not exit before the stop");
    } else {
        let deadline = Instant::now() + Duration::from_secs(20);
        while !pid_file.exists() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(pid_file.exists(), "the grandchild pid file did not appear within 20 seconds");
        match case {
            StopCase::FamilyStop => family.stop(&mut child),
            StopCase::AtLimit => assert_eq!(
                family.wait(&mut child, Some(Instant::now() + Duration::from_secs(8))).unwrap(),
                cjin_runner::WaitEnd::Deadline,
            ),
            StopCase::Orphan => unreachable!(),
        }
    }

    let grandchild_pid: u32 = std::fs::read_to_string(&pid_file).unwrap().trim().parse().unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    let (mut child_alive, mut grandchild_alive);
    loop {
        child_alive = alive(child_pid);
        grandchild_alive = alive(grandchild_pid);
        if (!child_alive && !grandchild_alive) || Instant::now() >= deadline {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    for (pid, still_alive) in [(child_pid, child_alive), (grandchild_pid, grandchild_alive)] {
        if still_alive {
            let _ = Command::new("taskkill").args(["/F", "/PID", &pid.to_string()]).output();
        }
    }
    assert!(!child_alive, "child {child_pid} outlived the stopped run");
    assert!(!grandchild_alive, "grandchild {grandchild_pid} outlived the stopped run");
}

macro_rules! stop_cases {
    ($( $name:ident => $case:expr ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                stopped_tree($case);
            }
        )+
    };
}

stop_cases! {
    family_stop_ends_the_tree => StopCase::FamilyStop,
    family_wait_at_its_limit => StopCase::AtLimit,
    family_wait_ends_an_orphaned_grandchild => StopCase::Orphan,
}
