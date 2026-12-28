// codechi:test zit

use serde_json::Value;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use crate::write::write;

fn command(top: &Path, temp: &Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_cjin"));
    let home = std::env::var_os("HOME").map(PathBuf::from);
    for (var, built, under_home) in [
        ("RUSTUP_HOME", option_env!("RUSTUP_HOME"), Some(".rustup")),
        ("CARGO_HOME", option_env!("CARGO_HOME"), Some(".cargo")),
        ("RUSTUP_TOOLCHAIN", option_env!("RUSTUP_TOOLCHAIN"), None),
        ("CARGO", option_env!("CARGO"), Some(".cargo/bin/cargo")),
    ] {
        if std::env::var_os(var).is_none() {
            if let Some(value) = built.map(PathBuf::from).or_else(|| Some(home.as_ref()?.join(under_home?))) {
                cmd.env(var, value);
            }
        }
    }
    cmd.current_dir(top).env_remove("CJIN_CONFIG")
        .env("HOME", temp.join("home"))
        .env("USERPROFILE", temp.join("home"))
        .env("XDG_STATE_HOME", temp.join("xdg"))
        .env("CJIN_STATE_DIR", temp.join("jin"))
        .env("CCTING_STATE_DIR", temp.join("ting"))
        .env("CARGO_TARGET_DIR", temp.join("target"))
        .env("CJIN_CCTING", temp.join("no-such-ccting"));
    cmd
}

fn sample_repo(temp: &Path, case: &str) -> PathBuf {
    let top = temp.join("repo");
    std::fs::create_dir_all(temp.join("home")).unwrap();
    write(&top, "jin.toml", "levels=['zut','zit','rit']\n[[runner]]\nname='rs'\nkind='cargo'\nroots=['pkg']\n[[zone]]\nname='pkg'\npaths=['pkg']\n");
    write(&top, "pkg/Cargo.toml", "[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n");
    write(&top, "pkg/Cargo.lock", "version = 3\n\n[[package]]\nname = 'sample'\nversion = '0.1.0'\n");
    write(&top, "pkg/src/lib.rs", "// codechi:test zut\n#[test] fn sample() { assert!(true); }\n");
    for git_args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "fixture"]] {
        let out = Command::new("git").current_dir(&top).args(git_args).output().unwrap();
        assert!(out.status.success(), "{case}: git {git_args:?}: {out:?}");
    }
    top
}

fn contains_log(dir: &Path) -> bool {
    if !dir.exists() { return false; }
    std::fs::read_dir(dir).unwrap().any(|entry| {
        let path = entry.unwrap().path();
        if path.is_dir() { contains_log(&path) } else { path.file_name().is_some_and(|name| name == "tool-faults.log") }
    })
}

fn fields(line: &str) -> Vec<Value> {
    let mut rest = line.strip_prefix('{').unwrap();
    let mut values = Vec::new();
    for (index, key) in ["time", "tool", "version", "reason", "folder", "minutes_lost"].iter().enumerate() {
        if index != 0 { rest = rest.strip_prefix(", ").unwrap(); }
        rest = rest.strip_prefix(format!("\"{key}\": ").as_str()).unwrap();
        let mut stream = serde_json::Deserializer::from_str(rest).into_iter::<Value>();
        let value = stream.next().unwrap().unwrap();
        let consumed = stream.byte_offset();
        let token = &rest[..consumed];
        if *key == "minutes_lost" {
            let (whole, decimal) = token.split_once('.').unwrap();
            assert!(!whole.is_empty() && whole.bytes().all(|b| b.is_ascii_digit()));
            assert_eq!(decimal.len(), 1);
            assert!(decimal.bytes().all(|b| b.is_ascii_digit()));
            assert!(value.as_f64().unwrap() >= 0.0);
        }
        values.push(value);
        rest = &rest[consumed..];
    }
    assert_eq!(rest, "}");
    values
}

fn check_time(time: &str) {
    let bytes = time.as_bytes();
    assert_eq!(bytes.len(), 20, "{time}");
    for (index, byte) in bytes.iter().enumerate() {
        match index {
            4 | 7 => assert_eq!(*byte, b'-'),
            10 => assert_eq!(*byte, b'T'),
            13 | 16 => assert_eq!(*byte, b':'),
            19 => assert_eq!(*byte, b'Z'),
            _ => assert!(byte.is_ascii_digit(), "{time}"),
        }
    }
}

#[test]
fn tool_faults_are_logged_for_the_whole_call() {
    let mut failed = Vec::new();
    for (case, args, test_body, expected_exit, tool, reason) in [
        ("ended usage", &["no-such-verb"][..], "assert!(true);", Some(4), "ccjin", "usage"),
        ("gone around", &["prove", "--level", "zut"][..], "assert!(true);", None, "ccting", "ting-not-ready"),
        ("fault before failure", &["prove", "--level", "zut"][..], "assert!(false);", Some(1), "ccting", "ting-not-ready"),
    ] {
        let result = std::panic::catch_unwind(|| {
            let temp = tempfile::tempdir().unwrap();
            let top = sample_repo(temp.path(), case);
            if case == "fault before failure" {
                write(&top, "pkg/src/lib.rs", &format!("// codechi:test zut\n#[test] fn sample() {{ {test_body} }}\n"));
            }
            let version = command(&top, temp.path()).arg("--version").output().unwrap();
            assert!(version.status.success(), "{case}: {version:?}");
            let version = String::from_utf8(version.stdout).unwrap();
            let version = version.trim().strip_prefix("cjin ").unwrap();
            let output = command(&top, temp.path()).args(args).output().unwrap();
            let log = temp.path().join("home/.local/state/code-chi/tool-faults.log");
            assert!(log.is_file(), "{case}: fault log missing at {}: {output:?}", log.display());
            if let Some(exit) = expected_exit {
                assert_eq!(output.status.code(), Some(exit), "{case}: {output:?}");
            }
            let text = std::fs::read_to_string(log).unwrap();
            assert!(text.ends_with('\n'), "{case}: incomplete JSON line");
            let lines: Vec<_> = text.lines().collect();
            if case == "ended usage" || case == "fault before failure" { assert_eq!(lines.len(), 1, "{case}: {text}"); }
            let mut pairs = HashSet::new();
            let mut found = false;
            for line in lines {
                let values = fields(line);
                check_time(values[0].as_str().unwrap());
                let actual_tool = values[1].as_str().unwrap();
                let actual_reason = values[3].as_str().unwrap();
                assert!(pairs.insert((actual_tool.to_owned(), actual_reason.to_owned())), "{case}: duplicate {line}");
                assert_eq!(values[2].as_str().unwrap(), if actual_tool == "ccting" { "unknown" } else { version }, "{case}: {line}");
                assert!(actual_tool == "ccting" || actual_tool == "ccjin", "{case}: {line}");
                assert_eq!(std::fs::canonicalize(values[4].as_str().unwrap()).unwrap(), std::fs::canonicalize(&top).unwrap(), "{case}: {line}");
                found |= actual_tool == tool && actual_reason == reason;
            }
            assert!(found, "{case}: missing ({tool}, {reason}): {text}; {output:?}");
            let xdg = temp.path().join("xdg");
            assert!(!xdg.exists() || std::fs::read_dir(xdg).unwrap().next().is_none(), "{case}: XDG state was used");
            assert!(!contains_log(&temp.path().join("jin")), "{case}: log under CJIN_STATE_DIR");
        });
        if result.is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn unwritable_fault_log_is_reported_before_the_ending() {
    const LOG: &str = "the tool fault log could not be written: ";
    let mut failed = Vec::new();
    for (case, args) in [
        ("stderr ending", &["no-such-verb"][..]),
        ("stdout text", &["prove", "--level", "zut"][..]),
        ("stdout json", &["prove", "--level", "zut", "--json"][..]),
    ] {
        let result = std::panic::catch_unwind(|| {
            let temp = tempfile::tempdir().unwrap();
            let top = sample_repo(temp.path(), case);
            std::fs::write(temp.path().join("home/.local"), b"not a directory").unwrap();
            let output = command(&top, temp.path()).args(args).output().unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            match case {
                "stderr ending" => {
                    assert_eq!(output.status.code(), Some(4), "{case}: {output:?}");
                    let lines: Vec<_> = stderr.lines().filter(|line| !line.trim().is_empty()).collect();
                    assert_eq!(lines.iter().filter(|line| line.contains(LOG)).count(), 1, "{case}: {output:?}");
                    assert!(!lines.last().is_some_and(|line| line.contains(LOG)), "{case}: {output:?}");
                    assert!(lines.last().is_some_and(|line| line.starts_with("cjin: ")), "{case}: {output:?}");
                    assert!(!stdout.contains(LOG), "{case}: {output:?}");
                }
                "stdout text" => {
                    assert_eq!(output.status.code(), Some(0), "{case}: {output:?}");
                    let lines: Vec<_> = stdout.lines().filter(|line| !line.trim().is_empty()).collect();
                    let prefix = format!("finding: {LOG}");
                    let logs: Vec<_> = lines.iter().enumerate().filter(|(_, line)| line.starts_with(&prefix)).map(|(at, _)| at).collect();
                    assert_eq!(logs.len(), 1, "{case}: {output:?}");
                    let ending = lines.iter().position(|line| line.ends_with(" exit 0"));
                    assert!(ending.is_some_and(|ending| logs[0] < ending), "{case}: {output:?}");
                    assert!(!stderr.contains(LOG), "{case}: {output:?}");
                }
                _ => {
                    let report: Value = serde_json::from_slice(&output.stdout)
                        .unwrap_or_else(|error| panic!("{case}: {error}: {output:?}"));
                    assert_eq!(output.status.code(), Some(0), "{case}: {output:?}");
                    assert_eq!(report["exit"], 0, "{case}: {output:?}");
                    let findings = report["findings"].as_array()
                        .unwrap_or_else(|| panic!("{case}: no findings array: {output:?}"));
                    assert_eq!(findings.iter().filter_map(Value::as_str).filter(|line| line.starts_with(LOG)).count(), 1, "{case}: {output:?}");
                    assert!(!stderr.contains(LOG), "{case}: {output:?}");
                }
            }
        });
        if result.is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[cfg(unix)]
struct RunningStop {
    child: Option<std::process::Child>,
    pid: PathBuf,
}

#[cfg(unix)]
impl RunningStop {
    fn kill_pytest(&self) {
        if let Ok(pid) = std::fs::read_to_string(&self.pid) {
            if !pid.is_empty() { let _ = Command::new("kill").args(["-KILL", &pid]).output(); }
        }
    }
}

#[cfg(unix)]
impl Drop for RunningStop {
    fn drop(&mut self) {
        if let Some(child) = &mut self.child {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.kill_pytest();
    }
}

#[cfg(unix)]
#[test]
fn unwritable_fault_log_precedes_a_told_stop() {
    use std::process::Stdio;
    use std::time::{Duration, Instant};

    let case = "stopped call";
    let temp = tempfile::tempdir().unwrap();
    let top = sample_repo(temp.path(), case);
    let pid = temp.path().join("pytest.pid");
    let pytest = std::env::var_os("PATH").and_then(|path| {
        std::env::split_paths(&path).map(|dir| dir.join("pytest")).find(|file| file.is_file())
    });
    let python = pytest.map(|path| {
        let script = std::fs::read_to_string(path).unwrap();
        script.lines().next().unwrap().strip_prefix("#!").unwrap().trim().to_string()
    }).unwrap_or_else(|| "python3".to_string());
    write(&top, "jin.toml", &format!("levels=['zut','zit','rit']\n[[runner]]\nname='py'\nkind='pytest'\nprogram={}\nroots=['z']\n[[zone]]\nname='z'\npaths=['z']\n", serde_json::to_string(&python).unwrap()));
    write(&top, "z/__init__.py", "");
    write(&top, "z/test_slow.py", &format!("# codechi:test zut\nimport os, time\n\ndef test_slow():\n    open({:?}, 'w').write(str(os.getpid()))\n    time.sleep(600)\n", pid.to_str().unwrap()));
    let staged = Command::new("git").current_dir(&top).args(["add", "-A"]).output().unwrap();
    assert!(staged.status.success(), "{case}: {staged:?}");
    std::fs::write(temp.path().join("home/.local"), b"not a directory").unwrap();
    let child = command(&top, temp.path()).args(["prove", "--level", "zut"])
        .stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let mut running = RunningStop { child: Some(child), pid };
    let started = Instant::now();
    while std::fs::read_to_string(&running.pid).map_or(true, |pid| pid.is_empty()) {
        if running.child.as_mut().unwrap().try_wait().unwrap().is_some() || started.elapsed() > Duration::from_secs(120) {
            let child = running.child.as_mut().unwrap();
            let _ = child.kill();
            running.kill_pytest();
            let output = running.child.take().unwrap().wait_with_output().unwrap();
            panic!("{case}: pytest did not start: {output:?}");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let child_pid = running.child.as_ref().unwrap().id().to_string();
    let _ = Command::new("kill").args(["-INT", &child_pid]).output().unwrap();
    let started = Instant::now();
    while running.child.as_mut().unwrap().try_wait().unwrap().is_none() {
        if started.elapsed() > Duration::from_secs(120) {
            let _ = running.child.as_mut().unwrap().kill();
            running.kill_pytest();
            let output = running.child.take().unwrap().wait_with_output().unwrap();
            panic!("{case}: cjin did not stop: {output:?}");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    running.kill_pytest();
    let output = running.child.take().unwrap().wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(5), "{case}: {output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let streams: Vec<Vec<&str>> = [&*stdout, &*stderr].iter()
        .map(|stream| stream.lines().filter(|line| !line.trim().is_empty()).collect()).collect();
    let logs: Vec<_> = streams.iter().enumerate().flat_map(|(stream, lines)| lines.iter().enumerate()
        .filter(|(_, line)| line.contains("the tool fault log could not be written: "))
        .map(move |(line, _)| (stream, line))).collect();
    let told: Vec<_> = streams.iter().enumerate().flat_map(|(stream, lines)| lines.iter().enumerate()
        .filter(|(_, line)| line.strip_prefix("finding: ").or_else(|| line.strip_prefix("cjin: ")).unwrap_or(line)
            .starts_with("Jin was told to stop; "))
        .map(move |(line, _)| (stream, line))).collect();
    assert_eq!(logs.len(), 1, "{case}: {output:?}");
    assert_eq!(told.len(), 1, "{case}: {output:?}");
    let (log_stream, log_line) = logs[0];
    let (told_stream, told_line) = told[0];
    assert_eq!(told_line + 1, streams[told_stream].len(), "{case}: {output:?}");
    assert!(log_line + 1 < streams[log_stream].len(), "{case}: {output:?}");
    assert!(log_stream == told_stream && log_line < told_line, "{case}: {output:?}");
}
