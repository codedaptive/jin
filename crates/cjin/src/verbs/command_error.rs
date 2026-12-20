use super::command_said::command_said;
use crate::error_exit::error_exit;
use crate::stop_said::stop_said;

pub(super) fn command_error(error: &str) -> i32 {
    let (exit, message, ended) = error_exit(error, false);
    if let Some(line) = cjin_runner::take_held_open_line() {
        eprintln!("cjin: {line}");
    }
    eprintln!("{}", command_said(exit, &message, stop_said(usize::from(ended)).as_deref()));
    exit
}
