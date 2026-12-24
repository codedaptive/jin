// codechi:test validation
#![cfg(unix)]

use super::scratch_ting::ScratchTing;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[test]
fn call_returns_while_descendant_holds_output_open() {
    struct Sleeper(PathBuf);

    impl Drop for Sleeper {
        fn drop(&mut self) {
            if let Ok(pid) = fs::read_to_string(&self.0) {
                if let Ok(pid) = pid.trim().parse::<u32>() {
                    if pid > 1 {
                        let _ = Command::new("kill")
                            .arg(pid.to_string())
                            .stdin(Stdio::null())
                            .stdout(Stdio::null())
                            .stderr(Stdio::null())
                            .status();
                    }
                }
            }
        }
    }

    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("ccting");
    let pidfile = dir.path().join("sleeper.pid");
    fs::write(&script, "#!/bin/sh\nif [ \"$1\" = daemon ]; then exit 0; fi\nsleep 300 &\nprintf '%s\\n' \"$!\" > \"${0%/*}/sleeper.pid\"\nprintf 'known stdout\\n'\nprintf 'known stderr\\n' >&2\nexit 3\n").unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();

    let sleeper = Sleeper(pidfile.clone());
    let scratch = ScratchTing::with_program(script);
    let output = scratch.call(["init", "x"]);
    let pid = fs::read_to_string(pidfile);
    let alive = pid.as_ref().ok().and_then(|pid| {
        Command::new("kill")
            .args(["-0", pid.trim()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .ok()
    }).is_some_and(|status| status.success());
    drop(sleeper);

    assert_eq!(output.status.code(), Some(3));
    assert_eq!(output.stdout, b"known stdout\n");
    assert_eq!(output.stderr, b"known stderr\n");
    assert!(alive, "background sleeper was not alive when call returned: {pid:?}");
}
