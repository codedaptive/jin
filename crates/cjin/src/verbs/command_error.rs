use super::command_ending::command_ending;
use crate::call_elapsed::call_elapsed;
use crate::error_exit::error_exit;
use crate::stop_said::stop_said;
use crate::tool_fault_log::{meet_said, FAULTS_MET};
use std::sync::atomic::Ordering;

pub(super) fn command_error(error: &str) -> i32 {
    let (exit, message, ended) = error_exit(error, false);
    meet_said(&FAULTS_MET, &message, call_elapsed());
    let held = cjin_runner::take_held_open_line();
    let stop = stop_said(usize::from(ended),
        crate::saved::saved(error, crate::SAVE_LOST.load(Ordering::SeqCst)));
    eprintln!("{}", command_ending(exit, &message, stop, held));
    exit
}
