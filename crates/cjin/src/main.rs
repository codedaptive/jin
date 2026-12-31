mod answer;
mod answered;
#[cfg(test)]
mod answered_tests;
mod context;
mod error_exit;
mod exit_stop_line;
#[cfg(test)]
mod exit_stop_line_tests;
#[cfg(test)]
mod error_exit_tests;
mod git_fault;
#[cfg(test)]
mod git_fault_tests;
mod internal_path;
mod missing_reads;
mod named_fault;
#[cfg(test)]
mod named_fault_tests;
mod output_deadline;
mod protected_note;
#[cfg(test)]
mod protected_note_tests;
mod prove;
mod refusal_fault;
#[cfg(test)]
mod refusal_fault_tests;
mod runners;
mod save_failed;
#[cfg(test)]
mod save_failed_tests;
mod save_kept;
#[cfg(test)]
mod save_kept_tests;
mod stop_exit;
#[cfg(test)]
mod stop_exit_tests;
mod stop_line;
#[cfg(test)]
mod stop_line_tests;
mod stop_said;
mod stop_signals;
mod store_call;
mod ting_refusal;
#[cfg(test)]
mod ting_refusal_tests;
mod tool_fault;
#[cfg(test)]
mod tool_fault_tests;
mod unwritten;
mod verbs;
mod wait_written;
#[cfg(test)]
mod wait_written_tests;
mod on_unusable;
mod unusable_store;
mod with_store;
mod write_whole;
#[cfg(test)]
mod write_whole_tests;

use std::sync::atomic::AtomicBool;

pub(crate) static STARTED: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
pub(crate) static STOP_SAID: AtomicBool = AtomicBool::new(false);
pub(crate) static SAVE_FAILED: AtomicBool = AtomicBool::new(false);

fn main() {
    stop_signals::install_stop_signals();
    STARTED.get_or_init(std::time::Instant::now);
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = verbs::dispatch(&args);
    let stopped = cjin_runner::stop_requested();
    let exit = stop_exit::stop_exit(code, stopped);
    if stopped {
        if let Some(line) = exit_stop_line::exit_stop_line(&STOP_SAID, &SAVE_FAILED, cjin_runner::runs_ended()) {
            let repeat = if exit == 5 { " Repeat the same command." } else { "" };
            eprintln!("{line}{repeat}");
        }
    }
    std::process::exit(exit);
}
