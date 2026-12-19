// codechi:test zit
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

struct Fixture {
    repo: tempfile::TempDir,
    state: tempfile::TempDir,
    pid: PathBuf,
    child: Option<Child>,
}

impl Fixture {
    fn new(ignore_term: bool) -> Self {
        let repo = tempfile::tempdir().unwrap();
        let state = tempfile::tempdir().unwrap();
        std::fs::create_dir(state.path().join("home")).unwrap();
        std::fs::create_dir(state.path().join("ting")).unwrap();
        let pid = state.path().join("pytest.pid");
        let ting = state.path().join("ccting");
        std::fs::write(&ting, r##"#!/bin/sh
case "$1" in
  --version) echo '1.0.1 (fixture)' ;;
  tests) echo '{"tests":[{"path":"z/test_slow.py","level":"zut"}]}' ;;
  affected) cat >/dev/null; echo '{"affectedTests":["z/test_slow.py"],"testLevels":{"z/test_slow.py":"zut"},"uncertainTests":[],"completeness":{"complete":true,"reasons":[]},"staleFiles":[]}' ;;
  checkpoint)
    [ "$2" = --json ] || exit 2
    dir=$(dirname "$0")
    if [ ! -e "$dir/checkpoint-seen" ]; then
      touch "$dir/checkpoint-seen"
      echo '{"pending":1,"fresh":false}'
      exit 3
    fi
    echo '{"pending":0,"fresh":true}' ;;
  sync)
    dir=$(dirname "$0")
    mkdir "$dir/sync-lock" 2>/dev/null || exit 0
    echo $$ > "$dir/sync.pid"
    exec sleep 600 ;;
  *) exit 2 ;;
esac
"##).unwrap();
        std::fs::set_permissions(&ting, std::fs::Permissions::from_mode(0o700)).unwrap();
        let top = repo.path();
        std::fs::create_dir_all(top.join("z")).unwrap();
        let pytest = std::env::var_os("PATH").and_then(|path| {
            std::env::split_paths(&path).map(|dir| dir.join("pytest")).find(|file| file.is_file())
        });
        let python = pytest.map(|path| {
            let script = std::fs::read_to_string(path).unwrap();
            script.lines().next().unwrap().strip_prefix("#!").unwrap().trim().to_string()
        }).unwrap_or_else(|| "python3".to_string());
        std::fs::write(top.join("jin.toml"), format!(
            "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nprogram = {}\nroots = [\"z\"]\n\n[[zone]]\nname = \"z\"\npaths = [\"z\"]\n", serde_json::to_string(&python).unwrap()
        )).unwrap();
        std::fs::write(top.join("z/__init__.py"), "").unwrap();
        std::fs::write(top.join(".gitignore"), ".ccting/\n__pycache__/\n").unwrap();
        for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
            assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
        }
        let ignore = if ignore_term { "    signal.signal(signal.SIGTERM, signal.SIG_IGN)\n" } else { "" };
        std::fs::write(top.join("z/test_slow.py"), format!(
            "# codechi:test zut\nimport os, signal, time\n\ndef test_slow():\n{ignore}    open({:?}, 'w').write(str(os.getpid()))\n    time.sleep(600)\n", pid.to_str().unwrap()
        )).unwrap();
        assert!(Command::new("git").current_dir(top).args(["add", "-A"]).status().unwrap().success());
        Self { repo, state, pid, child: None }
    }

    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_cjin"));
        command.current_dir(self.repo.path()).env_remove("CJIN_CONFIG").env("CJIN_STATE_DIR", self.state.path())
            .env("HOME", self.state.path().join("home"))
            .env("CCTING_STATE_DIR", self.state.path().join("ting"))
            .env("CJIN_CCTING", self.state.path().join("ccting"))
            .args(["prove", "--level", "zut", "--json"]);
        command
    }

    fn start(&mut self) {
        self.child = Some(self.command().stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap());
        let start = Instant::now();
        while self.pytest_pid().is_none() || self.sync_pid().is_none() {
            if self.child.as_mut().unwrap().try_wait().unwrap().is_some() || start.elapsed() > Duration::from_secs(120) {
                let (out, _, _) = self.finish(Duration::from_secs(1));
                panic!("pytest did not start: stdout={} stderr={}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn signal(&self, signal: &str) {
        let pid = self.child.as_ref().unwrap().id().to_string();
        let _ = Command::new("kill").args([signal, &pid]).output().unwrap();
    }

    fn finish(&mut self, timeout: Duration) -> (Output, bool, bool) {
        let started = Instant::now();
        while self.child.as_mut().unwrap().try_wait().unwrap().is_none() {
            if started.elapsed() > timeout {
                self.child.as_mut().unwrap().kill().unwrap();
                self.kill_pytest();
                if let Some(pid) = self.sync_pid() {
                    let _ = Command::new("kill").args(["-KILL", &pid]).output();
                }
                let out = self.child.take().unwrap().wait_with_output().unwrap();
                panic!("cjin did not exit within {timeout:?}: {out:?}");
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let running = self.pytest_running();
        if running { self.kill_pytest(); }
        let sync_running = self.sync_pid().is_some_and(|pid| {
            let alive = Command::new("kill").args(["-0", &pid]).output().unwrap().status.success();
            if alive { let _ = Command::new("kill").args(["-KILL", &pid]).output(); }
            alive
        });
        let out = self.child.take().unwrap().wait_with_output().unwrap();
        (out, running, sync_running)
    }

    fn pytest_running(&self) -> bool {
        self.pytest_pid().is_some_and(|pid| Command::new("kill").args(["-0", &pid]).output().unwrap().status.success())
    }

    fn pytest_pid(&self) -> Option<String> {
        std::fs::read_to_string(&self.pid).ok().filter(|pid| !pid.is_empty())
    }

    fn sync_pid(&self) -> Option<String> {
        std::fs::read_to_string(self.state.path().join("sync.pid")).ok()
            .map(|pid| pid.trim().to_string()).filter(|pid| !pid.is_empty())
    }

    fn kill_pytest(&self) {
        if let Some(pid) = self.pytest_pid() {
            let _ = Command::new("kill").args(["-KILL", &pid]).output();
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        if let Some(child) = &mut self.child {
            if child.try_wait().unwrap().is_none() {
                let _ = child.kill();
                let _ = child.wait();
            }
            self.kill_pytest();
        }
        if let Some(pid) = self.sync_pid() {
            let _ = Command::new("kill").args(["-KILL", &pid]).output();
        }
    }
}

fn plan_selects_slow_test(output: &Output) -> bool {
    let plan: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|e| panic!("{e}: {output:?}"));
    plan["planned"].as_array().unwrap().iter().any(|row| {
        row.as_str().unwrap().contains("z/test_slow.py")
    }) && plan["answered"] == 0
}

#[test]
fn a_stop_signal_ends_the_run_and_exits_5() {
    let mut failures = Vec::new();
    for (name, signal) in [("SIGINT", "-INT"), ("SIGTERM", "-TERM"), ("SIGHUP", "-HUP")] {
        let result = std::panic::catch_unwind(|| {
            let mut fixture = Fixture::new(false);
            fixture.start();
            fixture.signal(signal);
            let (out, running, sync_running) = fixture.finish(Duration::from_secs(120));
            assert_eq!(out.status.code(), Some(5), "{name}: {out:?}");
            assert!(!running, "{name}: pytest was still alive after cjin exited: {out:?}");
            assert!(!sync_running, "{name}: background sync outlived cjin: {out:?}");
            let message = format!("{}\n{}", String::from_utf8_lossy(&out.stderr), String::from_utf8_lossy(&out.stdout));
            assert_eq!(message.matches("cjin was told to stop: it ended").count(), 1, "{name}: {out:?}");
            let line = message.lines().find(|line| line.contains("cjin was told to stop: it ended")).unwrap();
            assert!(line.chars().any(|ch| ch.is_ascii_digit()), "{name}: {line}");
            assert!(!message.contains("cannot be used"), "{name}: {out:?}");
            let plan = fixture.command().arg("--plan").output().unwrap();
            assert!(plan.status.success() && plan_selects_slow_test(&plan), "{name}: {plan:?}");
        });
        if let Err(error) = result { failures.push((name, error)); }
    }
    assert!(failures.is_empty(), "signal cases failed: {:?}", failures.iter().map(|(name, _)| name).collect::<Vec<_>>());
}

#[test]
fn a_second_signal_kills_what_runs_and_exits_5() {
    let mut fixture = Fixture::new(true);
    fixture.start();
    fixture.signal("-INT");
    fixture.signal("-INT");
    let (out, running, _) = fixture.finish(Duration::from_secs(120));
    assert_eq!(out.status.code(), Some(5), "{out:?}");
    assert!(!running, "pytest was still alive after cjin exited: {out:?}");
}
