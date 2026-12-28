use super::told_ending::told_ending;
use crate::call_elapsed::call_elapsed;
use crate::error_exit::error_exit;
use crate::stop_said::stop_said;
use crate::tool_fault_log::{meet_said, FAULTS_MET};
use cjin_runner::RunFault;
use std::sync::atomic::Ordering;

pub(super) fn command_error(error: &RunFault) -> i32 {
    let (exit, message) = error_exit(error, false, false);
    meet_said(&FAULTS_MET, &message, call_elapsed());
    let ending = told_ending(
        error, exit, &message, cjin_runner::take_held_open_line(), cjin_runner::runs_ended(),
        crate::SAVE_LOST.load(Ordering::SeqCst), &stop_said,
    );
    crate::tool_fault_log::log_on_stderr();
    eprintln!("{ending}");
    exit
}
