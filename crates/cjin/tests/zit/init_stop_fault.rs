// codechi:test zit
#![cfg(unix)]

use crate::commit_all::commit_all;
use crate::init_command::init_command;
use crate::interpreter::interpreter;
use crate::scratch_ting::ScratchTing;
use crate::write::write;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

struct Running {
    child: Child,
    pid: PathBuf,
}

impl Running {
    fn kill_python(&self) {
        if let Ok(pid) = std::fs::read_to_string(&self.pid) {
            if !pid.trim().is_empty() {
                let _ = Command::new("kill").args(["-KILL", pid.trim()]).output();
            }
            let _ = std::fs::remove_file(&self.pid);
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        self.kill_python();
    }
}

#[test]
fn init_names_a_fault_met_before_a_told_stop() {
    let mut failed = Vec::new();
    for (case, fault, expected) in [("fault before told stop", true, 4), ("told stop only", false, 5)] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let top = dir.path();
            let ting = ScratchTing::new();
            let pid = top.join("pytest.pid");
            let first = if fault {
                "[[runner]]\nname = \"pa\"\nkind = \"pytest\"\nprogram = \"cjin-intentionally-missing-python\"\nroots = [\"tests/a\"]\n\n"
            } else { "" };
            write(top, "src/shop.py", "def value():\n    return 1\n");
            write(top, "tests/a/test_a.py", "def test_a():\n    assert True\n");
            write(top, "tests/b/test_b.py", "def test_b():\n    assert True\n");
            write(top, "tests/b/conftest.py", &format!(
                "import os, time\nwith open({:?}, 'w') as f:\n    f.write(str(os.getpid()))\ntime.sleep(600)\n", pid.to_str().unwrap()
            ));
            write(top, ".gitignore", ".ccting/\n__pycache__/\npytest.pid\n");
            write(top, "jin.toml", &format!(
                "levels = [\"zut\", \"zit\", \"rit\"]\n\n{first}[[runner]]\nname = \"pb\"\nkind = \"pytest\"\nprogram = {}\nroots = [\"tests/b\"]\n\n[[zone]]\nname = \"shop\"\npaths = [\"src\"]\n", serde_json::to_string(&interpreter()).unwrap()
            ));
            commit_all(top);
            let indexed = ting.call("init", top);
            assert!(indexed.status.success(), "{case}: {indexed:?}");
            let child = init_command(top, &ting).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
            let mut running = Running { child, pid };
            let start = Instant::now();
            while std::fs::read_to_string(&running.pid).map_or(true, |s| s.trim().is_empty()) {
                assert!(running.child.try_wait().unwrap().is_none(), "{case}: cjin exited before pytest started");
                assert!(start.elapsed() < Duration::from_secs(120), "{case}: pytest did not start");
                std::thread::sleep(Duration::from_millis(50));
            }
            assert!(Command::new("kill").args(["-INT", &running.child.id().to_string()]).status().unwrap().success());
            let start = Instant::now();
            while running.child.try_wait().unwrap().is_none() {
                assert!(start.elapsed() < Duration::from_secs(120), "{case}: cjin did not exit");
                std::thread::sleep(Duration::from_millis(50));
            }
            running.kill_python();
            let mut stdout = String::new();
            let mut stderr = String::new();
            use std::io::Read as _;
            running.child.stdout.take().unwrap().read_to_string(&mut stdout).unwrap();
            running.child.stderr.take().unwrap().read_to_string(&mut stderr).unwrap();
            let status = running.child.wait().unwrap();
            let text = format!("{stdout}\n{stderr}");
            assert_eq!(status.code(), Some(expected), "{case}: {text}");
            if fault {
                assert!(text.contains("cjin-intentionally-missing-python") && text.contains("tool-missing"), "{case}: {text}");
                assert!(stderr.lines().rev().find(|line| !line.trim().is_empty()).is_some_and(|line| line.starts_with("cjin: tool fault: tool-missing;")), "{case}: {text}");
                assert!(!text.contains("Repeat the same command."), "{case}: {text}");
            } else {
                assert!(!text.lines().any(|line| line.starts_with("cjin: tool fault:")), "{case}: {text}");
                assert!(stderr.lines().rev().find(|line| !line.trim().is_empty()).is_some_and(|line| line.ends_with("Repeat the same command.")), "{case}: {text}");
            }
        });
        if result.is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
