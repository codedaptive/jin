use super::command_ending::command_ending;
use super::error_told::error_told;
use crate::call_elapsed::call_elapsed;
use crate::error_exit::error_exit;
use crate::stop_said::stop_said;
use crate::tool_fault_log::{meet_said, FAULTS_MET};
use cjin_runner::RunFault;
use std::sync::atomic::Ordering;

pub(super) fn command_error(error: &RunFault) -> i32 {
    let (exit, message) = error_exit(error, false, false);
    meet_said(&FAULTS_MET, &message, call_elapsed());
    let held = cjin_runner::take_held_open_line();
    let ended = usize::try_from(cjin_runner::runs_ended()).unwrap_or(usize::MAX);
    let stop = error_told(error.message(), crate::SAVE_LOST.load(Ordering::SeqCst), ended, false, &stop_said);
    eprintln!("{}", command_ending(exit, &message, stop, held));
    exit
}
