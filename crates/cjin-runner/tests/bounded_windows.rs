// codechi:test zit
#![cfg(windows)]

use std::process::Command;
use std::time::{Duration, Instant};

fn alive(pid: u32) -> bool {
    let output = Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/NH", "/FO", "CSV"])
        .output()
        .unwrap();
    assert!(output.status.success(), "tasklist failed for {pid}");
    String::from_utf8_lossy(&output.stdout).contains(&format!("\"{pid}\""))
}

#[test]
fn a_command_stopped_at_the_bound_takes_every_process_it_started_with_it() {
    let dir = tempfile::tempdir().unwrap();
    let pid_file = dir.path().join("pid");
    let path = pid_file.to_string_lossy().replace('\'', "''");
    let script = format!(
        "$p = Start-Process -PassThru -WindowStyle Hidden -FilePath ping -ArgumentList '-n','120','127.0.0.1'; \
         Set-Content -LiteralPath '{path}.tmp' -Value $p.Id; \
         Move-Item -LiteralPath '{path}.tmp' -Destination '{path}'; Start-Sleep 120"
    );
    let mut command = procio::Cmd::new("powershell");
    command.args = vec!["-NoProfile".into(), "-NonInteractive".into(), "-Command".into(), script.into()];
    let started = Instant::now();
    cjin_runner::bound_invocation(started + Duration::from_secs(5));
    let ended = cjin_runner::run_bounded(&command);
    let elapsed = started.elapsed();

    let deadline = Instant::now() + Duration::from_secs(10);
    while !pid_file.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    let pid: u32 = std::fs::read_to_string(pid_file).expect("missing grandchild pid").trim().parse().unwrap();
    let mut survivor = alive(pid);
    while survivor && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(100));
        survivor = alive(pid);
    }
    if survivor {
        let _ = Command::new("taskkill").args(["/F", "/PID", &pid.to_string()]).output();
    }
    assert!(!survivor, "grandchild {pid} outlived the bound");
    assert!(elapsed < Duration::from_secs(20), "command took {elapsed:?} with a 5 s bound");
    let ended = ended.unwrap();
    assert!(ended.status.is_none() && ended.bounded);
}
