// codechi:test zit
#![cfg(unix)]
use cjin_repo::Repository;
use cjin_repo_git::Git;
use cjin_runner::RunFault;
use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, Instant};

fn alive(pid: &str) -> bool {
    std::process::Command::new("kill").args(["-0", pid]).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success())
}

struct Holder(String);

impl Drop for Holder {
    fn drop(&mut self) {
        let _ = std::process::Command::new("kill").arg(&self.0).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
        let end = Instant::now() + Duration::from_secs(5);
        while alive(&self.0) && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

#[test]
fn a_git_that_never_reads_its_input_does_not_hold_the_call() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path().canonicalize().unwrap();
    let real = std::process::Command::new("which").arg("git").output().unwrap();
    let real = String::from_utf8(real.stdout).unwrap().trim().to_string();
    let bin = top.join("bin");
    std::fs::create_dir(&bin).unwrap();
    let script = bin.join("git");
    std::fs::write(&script, format!("#!/bin/sh\nif [ \"$3\" = cat-file ]; then\n    exec 3<&0\n    sleep 60 <&3 3<&- >/dev/null 2>&1 &\n    echo $! > \"$2/holder-pid\"\n    exit 0\nfi\nexec '{real}' \"$@\"\n")).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::var("PATH").unwrap_or_default();
    std::env::set_var("PATH", format!("{}:{path}", bin.display()));
    let ids: Vec<String> = (0..5000).map(|n| format!("{n:040x}")).collect();
    let answer = Git.blobs(&top, &ids);
    let pid = std::fs::read_to_string(top.join("holder-pid")).unwrap().trim().to_string();
    let holder = Holder(pid.clone());
    assert_eq!(answer, Err(RunFault::Failed("4:git cat-file --batch: ended without reading all the input it was given; tool fault: git; slower path: the same command once git answers".to_string())));
    assert!(alive(&pid), "the holder was not running when the call returned: {answer:?}");
    drop(holder);
    assert!(!alive(&pid), "the holder outlived the test");
}
