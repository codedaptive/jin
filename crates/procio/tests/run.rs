// codechi:test zit
//! procio's integration tests for the runner: `run` and `which` on real programs, with a throwaway dir
//! where a test needs files.

mod common;

use std::ffi::OsString;
use std::fs;
#[cfg(unix)]
use std::process::{Command, Stdio};
use std::time::Duration;

use common::{shell, TempDir};
#[cfg(windows)]
use common::unix_text;
use procio::{run, which, Cmd, ProcError};

const MISSING: &str = "procio-no-such-program-zit";

#[cfg(unix)]
#[test]
fn spawn_error_of_classifies_start_failure() {
    use std::io::{Error, ErrorKind};

    for (program, kind, missing) in [
        ("/no/such/dir/tool", ErrorKind::NotFound, true),
        ("/bin/sh", ErrorKind::NotFound, false),
        ("/no/such/dir/tool", ErrorKind::PermissionDenied, false),
    ] {
        let command = Command::new(program);
        match procio::spawn_error_of(&command, Error::from(kind)) {
            ProcError::NotFound { program: actual } if missing => assert_eq!(actual, program),
            ProcError::Spawn { program: actual, io } if !missing => {
                assert_eq!(actual, program);
                assert_eq!(io.kind(), kind);
            }
            other => panic!("{program} {kind:?}: unexpected {other:?}"),
        }
    }
}

#[test]
fn true_exits_zero_with_empty_output() {
    #[cfg(unix)]
    let command = Cmd::new("true");
    #[cfg(windows)]
    let command = shell("", "exit 0");
    let out = run(&command).unwrap();
    assert_eq!(out.code, Some(0));
    assert_eq!(out.stdout, b"");
    assert_eq!(out.stderr, b"");
}

#[test]
fn false_is_an_answer_not_an_error() {
    #[cfg(unix)]
    let command = Cmd::new("false");
    #[cfg(windows)]
    let command = shell("", "exit 1");
    let out = run(&command).unwrap();
    assert_eq!(out.code, Some(1));
}

#[test]
fn missing_program_on_path_is_not_found() {
    match run(&Cmd::new(MISSING)) {
        Err(ProcError::NotFound { program }) => assert_eq!(program, OsString::from(MISSING)),
        other => panic!("expected NotFound, got {other:?}"),
    }
}

#[test]
fn missing_absolute_path_is_not_found() {
    let dir = TempDir::new();
    let path = dir.path("absent-program");
    match run(&Cmd::new(path.clone())) {
        Err(ProcError::NotFound { program }) => assert_eq!(program, path.into_os_string()),
        other => panic!("expected NotFound, got {other:?}"),
    }
}

#[test]
fn a_relative_program_under_a_cwd_without_it_is_not_found() {
    let dir = TempDir::new();
    let program = if cfg!(windows) { ".\\x.exe" } else { "./x.sh" };
    let cmd = Cmd { cwd: Some(dir.0.clone()), ..Cmd::new(program) };
    match run(&cmd) {
        Err(ProcError::NotFound { program: actual }) => assert_eq!(actual, OsString::from(program)),
        other => panic!("expected NotFound, got {other:?}"),
    }
}

// Windows also searches its system folders, so spawn could still find a program absent from PATH.
#[cfg(unix)]
#[test]
fn a_program_only_on_this_processs_path_is_not_found() {
    let dir = TempDir::new();
    let cmd = Cmd { env: vec![("PATH".into(), dir.0.clone().into())], ..Cmd::new("sh") };
    match run(&cmd) {
        Err(ProcError::NotFound { program }) => assert_eq!(program, OsString::from("sh")),
        other => panic!("expected NotFound, got {other:?}"),
    }
}

// Windows starts what find_program resolves against this process's folder, a different rule.
#[cfg(unix)]
#[test]
fn a_relative_path_entry_is_searched_under_the_cwd() {
    use std::os::unix::fs::PermissionsExt;

    assert!(!std::path::Path::new("bin/tool").exists());
    let dir = TempDir::new();
    fs::create_dir(dir.path("bin")).unwrap();
    let tool = dir.path("bin/tool");
    fs::write(&tool, "#!/bin/sh\necho under-cwd\nexit 0\n").unwrap();
    fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
    let cmd = Cmd {
        cwd: Some(dir.0.clone()),
        env: vec![("PATH".into(), "bin".into())],
        ..Cmd::new("tool")
    };
    let out = run(&cmd).unwrap();
    assert_eq!(out.code, Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).contains("under-cwd"));
}

#[test]
fn missing_cwd_with_existing_program_is_spawn() {
    let dir = TempDir::new();
    let program = if cfg!(windows) { "cmd" } else { "true" };
    match run(&Cmd { cwd: Some(dir.path("absent")), ..Cmd::new(program) }) {
        Err(ProcError::Spawn { program: actual, .. }) => assert_eq!(actual, OsString::from(program)),
        other => panic!("expected Spawn, got {other:?}"),
    }
}

#[test]
fn stdin_is_echoed_through_cat() {
    #[cfg(unix)]
    let command = Cmd::new("cat");
    #[cfg(windows)]
    let dir = TempDir::new();
    #[cfg(windows)]
    let command = common::batch(&dir, "stdin", &[r#"findstr /r "^""#]);
    // Windows input uses CRLF, the line ending findstr reads and writes, so no record is left unterminated.
    let input: &[u8] = if cfg!(windows) { b"hello\r\nprocio\r\n" } else { b"hello\nprocio\n" };
    let out = run(&Cmd { stdin: input.to_vec(), ..command }).unwrap();
    assert_eq!(out.code, Some(0));
    #[cfg(unix)]
    assert_eq!(out.stdout, b"hello\nprocio\n");
    #[cfg(windows)]
    assert_eq!(unix_text(&String::from_utf8(out.stdout).unwrap()), "hello\nprocio\n");
}

#[test]
fn large_output_on_both_pipes_does_not_deadlock() {
    #[cfg(unix)]
    let command = shell("head -c 1048576 /dev/zero; head -c 1048576 /dev/zero >&2", "");
    #[cfg(windows)]
    let dir = TempDir::new();
    #[cfg(windows)]
    fs::write(dir.path("payload"), vec![b'a'; 1_048_576]).unwrap();
    #[cfg(windows)]
    let command = Cmd {
        cwd: Some(dir.0.clone()),
        ..common::batch(&dir, "large-output", &["type payload", "type payload 1>&2"])
    };
    let out = run(&Cmd { timeout: Some(Duration::from_secs(120)), ..command }).unwrap();
    assert_eq!(out.code, Some(0));
    assert_eq!(out.stdout.len(), 1_048_576);
    assert_eq!(out.stderr.len(), 1_048_576);
}

#[test]
fn timeout_kills_and_reaps_the_child() {
    let dir = TempDir::new();
    #[cfg(unix)]
    let pid_file = dir.path("pid");
    #[cfg(unix)]
    let command = shell(&format!("echo $$ > '{}'; exec sleep 30", pid_file.display()), "");
    #[cfg(unix)]
    let expected = OsString::from("sh");
    // A ticker: appends a line about once a second for as long as its cmd lives.
    #[cfg(windows)]
    let command = Cmd {
        cwd: Some(dir.0.clone()),
        ..common::batch(&dir, "ticker", &[":tick", "echo tick>>ticks", "ping -n 2 127.0.0.1 >nul", "goto tick"])
    };
    #[cfg(windows)]
    let expected = dir.path("ticker.cmd").into_os_string();
    let result = run(&Cmd { timeout: Some(Duration::from_secs(5)), ..command });
    match result {
        Err(ProcError::TimedOut { program, after }) => {
            assert_eq!(program, expected);
            assert_eq!(after, Duration::from_secs(5));
        }
        other => panic!("expected TimedOut, got {other:?}"),
    }
    // The killed cmd ran the loop; its ping grandchild writes nothing, so the file stops growing.
    #[cfg(windows)]
    {
        let before = fs::metadata(dir.path("ticks")).unwrap().len();
        assert!(before > 0, "the ticker never ticked");
        std::thread::sleep(Duration::from_secs(3));
        assert_eq!(fs::metadata(dir.path("ticks")).unwrap().len(), before, "the ticker still ticks after TimedOut");
    }
    // Unix zombies still answer kill -0 until reaped.
    #[cfg(unix)]
    {
        let pid = fs::read_to_string(&pid_file).unwrap().trim().to_string();
        let alive = Command::new("kill").args(["-0", &pid]).stderr(Stdio::null()).status().unwrap();
        assert!(!alive.success(), "child {pid} still exists after TimedOut");
    }
}

#[cfg(unix)]
fn kill_and_wait_gone(pid: &str) -> bool {
    Command::new("pkill").args(["-KILL", "-P", pid]).status().unwrap();
    Command::new("kill").args(["-KILL", pid]).stderr(Stdio::null()).status().unwrap();
    (0..60).any(|_| {
        if !Command::new("kill").args(["-0", pid]).stderr(Stdio::null()).status().unwrap().success() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(100));
        false
    })
}

#[cfg(unix)]
#[test]
fn run_returns_while_a_grandchild_holds_both_pipes() {
    let script = "sh -c 'sleep 5; echo late; echo late >&2' & echo $! > pid; echo out; echo err >&2; exit 3";
    for timeout in [None, Some(Duration::from_secs(60)), Some(Duration::from_secs(2))] {
        let dir = TempDir::new();
        let result = run(&Cmd { cwd: Some(dir.0.clone()), timeout, ..shell(script, "") });
        let pid = fs::read_to_string(dir.path("pid")).unwrap().trim().to_string();
        let alive = Command::new("kill").args(["-0", &pid]).stderr(Stdio::null()).status().unwrap().success();
        let children = Command::new("pgrep").args(["-P", &pid]).output();
        let shell_name = Command::new("ps").args(["-o", "ucomm=", "-p", &pid]).output().unwrap().stdout;
        let shell_name = String::from_utf8(shell_name).unwrap();
        let shell_name = shell_name.trim().rsplit('/').next().unwrap().to_string();
        let gone = kill_and_wait_gone(&pid);
        let sleep = String::from_utf8(children.unwrap().stdout).unwrap();
        let sleep = sleep.trim();
        assert!(!sleep.is_empty());
        assert!(alive, "holder {pid} was not alive when run returned, timeout {timeout:?}");
        assert!(gone, "holder {pid} still exists after kill");
        let out = result.unwrap();
        assert_eq!(out.code, Some(3));
        assert_eq!(out.stdout, b"out\n");
        assert_eq!(out.stderr, b"err\n");
        let line = out.held_open.unwrap();
        let mut holders = [(pid.parse::<u32>().unwrap(), shell_name.as_str()), (sleep.parse().unwrap(), "sleep")];
        holders.sort_unstable();
        let [first, second] = holders.map(|(pid, name)| format!("{name}, pid {pid}"));
        assert_eq!(line, format!("sh exited with its output held open by processes it left ({first}; {second}); what came later was not read"));
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn read_holders_names_the_process_holding_a_pipe_by_pid() {
    use std::os::fd::AsRawFd;
    let mut child = Command::new("sleep").arg("30").stdin(Stdio::null()).stdout(Stdio::piped()).spawn().unwrap();
    let ours = child.stdout.take().unwrap();
    let pipe = procio::pipe_id(ours.as_raw_fd()).unwrap();
    let holding = procio::read_holders(&[pipe]);
    let none = procio::read_holders(&[]);
    child.kill().unwrap();
    child.wait().unwrap();
    let after = procio::read_holders(&[pipe]);
    assert_eq!(holding, [procio::Holder { pid: child.id(), program: "sleep".into() }]);
    assert_eq!(none, []);
    assert_eq!(after, []);
}

#[cfg(unix)]
#[test]
fn timeout_kills_a_grandchild_while_the_child_still_runs() {
    let dir = TempDir::new();
    let cmd = Cmd {
        cwd: Some(dir.0.clone()),
        timeout: Some(Duration::from_secs(2)),
        ..shell("sleep 30 & echo $! > pid; sleep 30", "")
    };
    let result = run(&cmd);
    let pid = fs::read_to_string(dir.path("pid")).unwrap().trim().to_string();
    let gone = (0..60).any(|_| {
        if !Command::new("kill").args(["-0", &pid]).stderr(Stdio::null()).status().unwrap().success() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(100));
        false
    });
    if !gone {
        Command::new("kill").args(["-KILL", &pid]).status().unwrap();
    }
    assert!(matches!(result, Err(ProcError::TimedOut { .. })), "expected TimedOut, got {result:?}");
    assert!(gone, "grandchild {pid} still running after TimedOut");
}

#[test]
fn cwd_env_add_and_env_remove_apply() {
    let dir = TempDir::new();
    #[cfg(unix)]
    let command = shell(r#"pwd -P; echo "$PROCIO_TEST_A"; echo "${HOME-unset}""#, "");
    #[cfg(windows)]
    let command = common::batch(&dir, "cwd-env", &["cd", "echo %PROCIO_TEST_A%", "if defined USERPROFILE (echo set) else (echo unset)"]);
    let cmd = Cmd {
        cwd: Some(dir.0.clone()),
        env: vec![("PROCIO_TEST_A".into(), "yes".into())],
        env_remove: vec![if cfg!(windows) { "USERPROFILE" } else { "HOME" }.into()],
        ..command
    };
    let out = run(&cmd).unwrap();
    assert_eq!(out.code, Some(0));
    #[cfg(unix)]
    assert_eq!(String::from_utf8(out.stdout).unwrap(), format!("{}\nyes\nunset\n", fs::canonicalize(&dir.0).unwrap().display()));
    #[cfg(windows)]
    {
        let text = unix_text(&String::from_utf8(out.stdout).unwrap());
        let mut lines = text.lines();
        let cwd = lines.next().unwrap();
        assert!(cwd.eq_ignore_ascii_case(dir.0.to_str().unwrap()), "unexpected cwd: {cwd}");
        assert_eq!(lines.collect::<Vec<_>>(), ["yes", "unset"]);
    }
}

#[test]
fn which_finds_sh() {
    let found = which(if cfg!(windows) { "cmd" } else { "sh" }).unwrap();
    #[cfg(unix)]
    assert_eq!(found.file_name().unwrap(), "sh");
    #[cfg(windows)]
    assert!(found.file_name().unwrap().to_string_lossy().eq_ignore_ascii_case("cmd.exe"));
    assert!(found.exists());
}

#[test]
fn which_misses_an_absent_program() {
    assert_eq!(which(MISSING), None);
}
