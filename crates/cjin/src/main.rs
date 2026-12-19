mod context;
mod error_exit;
#[cfg(test)]
mod error_exit_tests;
mod prove;
mod protected_note;
#[cfg(test)]
mod protected_note_tests;
mod runners;
mod stop_exit;
#[cfg(test)]
mod stop_exit_tests;
mod stop_signals;
#[cfg(all(test, unix))]
mod stop_signals_tests;
mod ting_refusal;
#[cfg(test)]
mod ting_refusal_tests;
mod told_to_stop;
#[cfg(test)]
mod told_to_stop_tests;
mod tool_fault;
#[cfg(test)]
mod tool_fault_tests;
mod verbs;

pub(crate) static STARTED: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

pub(crate) static STOP_SAID: AtomicBool = AtomicBool::new(false);

use std::sync::atomic::AtomicBool;
use stop_exit::stop_exit;
use told_to_stop::told_to_stop;

fn main() {
    stop_signals::install_stop_signals();
    STARTED.get_or_init(std::time::Instant::now);
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = verbs::dispatch(&args);
    let stopped = cjin_runner::stop_requested();
    if stopped {
        cjin_ting_cli::end_watched_syncs();
        if let Some(line) = told_to_stop(&STOP_SAID, 0) {
            eprintln!("{line} Repeat the same command.");
        }
    }
    std::process::exit(stop_exit(code, stopped));
}
