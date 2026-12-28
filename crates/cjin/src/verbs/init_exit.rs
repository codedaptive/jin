use super::told_ending::told_ending;
use crate::error_exit::error_exit;
use crate::stop_said::stop_said;
use cjin_runner::RunFault;
use std::sync::atomic::Ordering;

pub(super) fn init_exit(error: &RunFault) -> i32 {
    let (exit @ 1, detail) = error_exit(error, true, false) else {
        return super::command_error(error);
    };
    let ending = told_ending(
        error, exit, &detail, cjin_runner::take_held_open_line(), cjin_runner::runs_ended(),
        crate::SAVE_LOST.load(Ordering::SeqCst), &stop_said,
    );
    eprintln!("{ending}");
    exit
}
