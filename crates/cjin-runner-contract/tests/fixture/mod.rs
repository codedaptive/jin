use std::{path::Path, process::Command};

pub fn git(top: &Path, args: &[&str]) -> String {
    let mut command = Command::new("git");
    procio::clear_git_overrides(&mut command);
    let output = command.env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", "/dev/null")
        .arg("-C").arg(top).args(args).output().unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}
