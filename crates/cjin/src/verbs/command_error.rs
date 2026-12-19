use crate::error_exit::error_exit;
use crate::told_to_stop::told_to_stop;

pub(super) fn command_error(error: &str) -> i32 {
    let (exit, message, ended) = error_exit(error, cjin_runner::stop_requested(), false);
    eprintln!("cjin: {message}");
    if exit == 5 {
        if let Some(line) = told_to_stop(&crate::STOP_SAID, usize::from(ended)) {
            eprintln!("{line}");
        }
    }
    exit
}
