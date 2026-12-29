use std::path::Path;
use std::process::Command;

pub fn git(top: &Path) -> Command {
    let mut command = Command::new("git");
    procio::clear_git_overrides(&mut command);
    command.arg("-C").arg(top);
    command
}
