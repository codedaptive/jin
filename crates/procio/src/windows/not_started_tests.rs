// codechi:test zit
use std::io;
use std::process::Command;

use super::not_started::not_started;
use crate::{Cmd, Outcome, RunSpec};

#[test]
fn not_started_counts_only_a_requested_stop() {
    let Some(row) = std::env::var_os("PROCIO_NOT_STARTED_ROW") else {
        for row in ["no stop", "stop"] {
            let mut command = Command::new(std::env::current_exe().unwrap());
            command.args([
                "windows::not_started_tests::not_started_counts_only_a_requested_stop",
                "--exact", "--test-threads=1",
            ]).env("PROCIO_NOT_STARTED_ROW", row);
            if row == "stop" {
                command.env("PROCIO_ROW_STOP", "1");
            } else {
                command.env_remove("PROCIO_ROW_STOP");
            }
            let output = command.output().unwrap();
            assert!(output.status.success(), "{row}: {output:?}");
            assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"), "{row}: {output:?}");
        }
        return;
    };
    let row = row.to_str().unwrap();
    let stop = std::env::var_os("PROCIO_ROW_STOP").is_some();
    let spec = RunSpec::new(Cmd::new("powershell"), std::env::temp_dir().join("procio-not-started.log"));
    let mut child = Command::new("powershell")
        .args(["-NoProfile", "-Command", "Start-Sleep -Seconds 30"])
        .spawn().unwrap();
    if stop {
        crate::request_stop();
    }
    let before = crate::runs_ended();
    let result = not_started(&spec, &mut child, &io::Error::other("job refused"));
    assert!(matches!(result.outcome, Outcome::CouldNotStart { .. }), "{row}: {:?}", result.outcome);
    assert_eq!(result.ended_by_jin, stop, "{row}");
    assert_eq!(crate::runs_ended() - before, u64::from(stop), "{row}");
}
