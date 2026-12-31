// codechi:test zit
#![cfg(all(unix, not(target_os = "macos")))]

use cjin_repo::Repository;
use cjin_repo_git::Git;
use cjin_runner::RunFault;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::process::Command;

#[test]
fn ignored_non_utf8_name_is_an_ignored_files_error() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    assert!(Command::new("git").args(["init", "-q"]).current_dir(top).status().unwrap().success());
    std::fs::write(top.join(".gitignore"), "*.log\n").unwrap();
    std::fs::write(top.join(OsStr::from_bytes(b"bad\xff.log")), "data").unwrap();
    let error = Git.files(top).unwrap_err();
    assert!(matches!(&error, RunFault::Failed(text) if text.starts_with("ignored files: ")), "{error:?}");
}
