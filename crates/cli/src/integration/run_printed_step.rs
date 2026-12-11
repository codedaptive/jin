//! Split a printed command on whitespace and run it without a shell from the folder where it was offered.
//! No sibling unit test: it is test support, and the tests that call it exercise it.
use std::path::Path;

pub(super) fn run_printed_step(command: &str, cwd: &Path) -> procio::Output {
    let words: Vec<_> = command.split_whitespace().collect();
    procio::run(&procio::Cmd {
        args: words[1..].iter().map(|word| (*word).into()).collect(),
        cwd: Some(cwd.to_path_buf()),
        env: vec![("GIT_CONFIG_GLOBAL".into(), "/dev/null".into())],
        ..procio::Cmd::new(words[0])
    }).unwrap()
}
