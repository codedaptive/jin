//! Run a printed command through a shell from the folder where it was offered.
use std::path::Path;

pub(super) fn run_printed_in_sh(sh: &Path, command: &str, cwd: &Path) -> procio::Output {
    procio::run(&procio::Cmd {
        args: vec!["-c".into(), command.into()],
        cwd: Some(cwd.to_path_buf()),
        env: vec![("GIT_CONFIG_GLOBAL".into(), "/dev/null".into())],
        ..procio::Cmd::new(sh.as_os_str())
    }).unwrap()
}
