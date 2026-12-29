use super::told_ending::told_ending;
use crate::error_exit::error_exit;
use crate::stop_said::stop_said;
use cjin_runner::RunFault;

pub(super) fn init_exit(error: &RunFault) -> i32 {
    let (exit @ 1, detail) = error_exit(error, true, false, None) else {
        return super::command_error(error);
    };
    let ending = told_ending(
        exit, &detail, cjin_runner::take_held_open_line(), cjin_runner::runs_ended(), None, &stop_said,
    );
    eprintln!("{ending}");
    exit
}
