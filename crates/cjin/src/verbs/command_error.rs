use crate::error_exit::error_exit;
use crate::stop_said::stop_said;
use std::sync::atomic::Ordering;

pub(super) fn command_error(error: &str) -> i32 {
    let (exit, message, ended) = error_exit(error, false);
    if let Some(line) = cjin_runner::take_held_open_line() {
        eprintln!("cjin: {line}");
    }
    match (exit, stop_said(usize::from(ended),
        crate::saved::saved(error, crate::SAVE_LOST.load(Ordering::SeqCst)))) {
        (5, Some(line)) => eprintln!("cjin: {message}\n{}", crate::repeat_said::repeat_said(&line)),
        (_, Some(line)) => eprintln!("{line}\ncjin: {message}"),
        (_, None) => eprintln!("cjin: {message}"),
    }
    exit
}
