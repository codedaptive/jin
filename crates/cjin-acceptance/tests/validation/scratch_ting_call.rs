// codechi:test validation
#![cfg(unix)]

use super::on_path::on_path;
use super::scratch_ting::ScratchTing;
use super::stand_in::stand_in;
use std::fs;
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
    let (program, _) = stand_in(dir.path(), "ccting", &on_path("python3"), false);
    let pidfile = dir.path().join("sleeper.pid");
    let code = format!(
        r#"import pathlib, subprocess, sys
child = subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(300)'])
pathlib.Path({:?}).write_text(str(child.pid))
sys.stdout.write('known stdout\n')
sys.stderr.write('known stderr\n')
sys.stdout.flush()
sys.stderr.flush()
sys.exit(3)
"#,
        pidfile.to_str().unwrap()
    );

    let sleeper = Sleeper(pidfile.clone());
    let scratch = ScratchTing::with_program(program);
    let output = scratch.call(["-c", &code, "init", "x"]);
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
