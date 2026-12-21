use crate::error_exit::error_exit;
use crate::stop_said::stop_said;

pub(super) fn command_error(error: &str, allow_finding: bool) -> i32 {
    let (exit, message, ended) = error_exit(error, allow_finding);
    let kept = !crate::save_failed::save_failed(error);
    if !kept {
        crate::SAVE_FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    if let Some(line) = cjin_runner::take_held_open_line() {
        eprintln!("cjin: {line}");
    }
    match (exit, stop_said(usize::from(ended), kept)) {
        (5, Some(line)) => eprintln!("cjin: {message}\n{line} Repeat the same command."),
        (_, Some(line)) => eprintln!("{line}\ncjin: {message}"),
        (_, None) => eprintln!("cjin: {message}"),
    }
    exit
}
