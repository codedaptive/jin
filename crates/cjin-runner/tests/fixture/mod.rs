use std::{path::Path, process::Command};

pub fn git(top: &Path) -> Command {
    let mut command = Command::new("git");
    procio::clear_git_overrides(&mut command);
    command.env("GIT_CONFIG_GLOBAL", "/dev/null").arg("-C").arg(top);
    command
}
