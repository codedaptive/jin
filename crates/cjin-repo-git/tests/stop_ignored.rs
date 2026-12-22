// codechi:test zit
#![cfg(unix)]

mod common;
use common::{alive, Holder};
use cjin_repo::Repository;
use cjin_repo_git::{git_lines, Git};
use std::time::{Duration, Instant};

#[test]
fn ignored_file_read_passes_a_stop_through_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path().canonicalize().unwrap();
    let bin = dir.path().join("bin");
    let pid_file = dir.path().join("ignored-pid");
    std::fs::create_dir(&bin).unwrap();
    git_lines(&top, &["init", "-q"]).unwrap();

    let real = std::process::Command::new("which").arg("git").output().unwrap();
    let real = String::from_utf8(real.stdout).unwrap().trim().to_string();
    let script = format!(
        "#!/bin/sh\nfor arg in \"$@\"; do\n  case \"$arg\" in\n    ls-files) files=1;;\n    -i) ignored=1;;\n  esac\ndone\nif [ \"$files\" = 1 ] && [ \"$ignored\" = 1 ]; then\n  printf '%s\\n' \"$$\" > '{pid_file}'\n  exec sleep 60\nfi\nexec '{real}' \"$@\"\n",
        pid_file = pid_file.display(),
        real = real,
    );
    std::fs::write(bin.join("git"), script).unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(bin.join("git"), std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::var("PATH").unwrap_or_default();
    std::env::set_var("PATH", format!("{}:{path}", bin.display()));

    let (send, receive) = std::sync::mpsc::channel();
    let at = top.clone();
    std::thread::spawn(move || send.send(Git.files(&at)).unwrap());
    let deadline = Instant::now() + Duration::from_secs(20);
    while !std::fs::read_to_string(&pid_file).is_ok_and(|text| text.ends_with('\n')) {
        assert!(Instant::now() < deadline, "the ignored file read never started");
        std::thread::sleep(Duration::from_millis(20));
    }
    let pid = std::fs::read_to_string(&pid_file).unwrap().trim().to_string();
    assert!(alive(&pid), "the ignored file read was not running before the stop");
    let _holder = Holder(pid_file.clone());
    cjin_runner::request_stop();

    let error = match receive.recv_timeout(Duration::from_secs(20)).unwrap() {
        Ok(_) => panic!("the ignored file read succeeded after the stop"),
        Err(error) => error,
    };
    assert!(error.contains("because Jin was told to stop"));
    assert!(cjin_runner::ended_by_stop(&error));
    assert!(!error.starts_with("ignored files"));

    let deadline = Instant::now() + Duration::from_secs(20);
    while alive(&pid) {
        assert!(Instant::now() < deadline, "the ignored file read outlived the stop");
        std::thread::sleep(Duration::from_millis(20));
    }
}
