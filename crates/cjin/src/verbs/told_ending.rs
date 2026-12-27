use super::command_ending::command_ending;
use super::error_told::error_told;
use cjin_runner::RunFault;

pub(super) fn told_ending(
    error: &RunFault, exit: i32, message: &str, held: Option<String>, ended: u64, lost: bool,
    said: &dyn Fn(usize) -> Option<String>,
) -> String {
    command_ending(exit, message, error_told(error.message(), lost, ended, said), held)
}
