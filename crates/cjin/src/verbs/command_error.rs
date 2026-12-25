use super::fault_ending::fault_ending;
use crate::call_elapsed::call_elapsed;
use crate::error_exit::error_exit;
use crate::stop_said::stop_said;
use crate::tool_fault_log::{meet_said, FAULTS_MET};
use std::sync::atomic::Ordering;

pub(super) fn command_error(error: &str) -> i32 {
    let (exit, message, ended) = error_exit(error, false);
    meet_said(&FAULTS_MET, &message, call_elapsed());
    if let Some(line) = cjin_runner::take_held_open_line() {
        eprintln!("cjin: {line}");
    }
    match (exit, stop_said(usize::from(ended),
        crate::saved::saved(error, crate::SAVE_LOST.load(Ordering::SeqCst)))) {
        (5, Some(line)) => eprintln!("cjin: {message}\n{}", crate::repeat_said::repeat_said(&line)),
        (5, None) => eprintln!("cjin: {message}"),
        (_, Some(line)) => eprintln!("{}", fault_ending(&format!("{line}\n{message}"))),
        (_, None) => eprintln!("{}", fault_ending(&message)),
    }
    exit
}
