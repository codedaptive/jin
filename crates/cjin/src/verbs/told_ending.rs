use super::command_ending::command_ending;
use super::error_told::error_told;

pub(super) fn told_ending(
    exit: i32, message: &str, held: Option<String>, ended: u64, kept: Option<bool>, said: &dyn Fn(usize) -> Option<String>,
) -> String {
    command_ending(exit, message, error_told(kept, ended, said), held)
}
