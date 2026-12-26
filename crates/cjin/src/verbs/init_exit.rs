use super::command_ending::command_ending;
use crate::error_exit::error_exit;
use cjin_runner::RunFault;

pub(super) fn init_exit(error: &RunFault) -> i32 {
    let (1, detail) = error_exit(error, true, false) else {
        return super::command_error(error);
    };
    eprintln!("{}", command_ending(1, &detail, None, cjin_runner::take_held_open_line()));
    1
}
