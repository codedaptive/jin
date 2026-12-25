use crate::call_elapsed::call_elapsed;
use crate::error_exit::error_exit;
use crate::fault_ending::fault_ending;
use crate::repeat_said::repeat_said;
use crate::stop_said::stop_said;
use crate::tool_fault_log::{meet_said, FAULTS_MET};
use std::sync::atomic::Ordering;

pub(super) fn command_error(error: &str) -> i32 {
    let (exit, message, ended) = error_exit(error, false);
    meet_said(&FAULTS_MET, &message, call_elapsed());
    let held = cjin_runner::take_held_open_line();
    let ending = match (exit, stop_said(usize::from(ended),
        crate::saved::saved(error, crate::SAVE_LOST.load(Ordering::SeqCst)))) {
        (5, stop) => held.into_iter()
            .chain([format!("cjin: {message}")])
            .chain(stop.map(|line| repeat_said(&line)))
            .collect::<Vec<_>>()
            .join("\n"),
        (_, Some(line)) => fault_ending(held, &format!("{line}\n{message}")),
        (_, None) => fault_ending(held, &message),
    };
    eprintln!("{ending}");
    exit
}
