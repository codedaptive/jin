mod context;
mod error_exit;
#[cfg(test)]
mod error_exit_tests;
mod fault_log;
mod fault_tag;
#[cfg(test)]
mod fault_tag_tests;
mod git_fault;
#[cfg(test)]
mod git_fault_tests;
mod internal_path;
mod jin_version;
mod missing_reads;
mod protected_note;
#[cfg(test)]
mod protected_note_tests;
mod prove;
mod refusal_fault;
#[cfg(test)]
mod refusal_fault_tests;
mod runners;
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
mod verbs;
mod with_store;

use std::sync::atomic::AtomicBool;

pub(crate) static STARTED: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
pub(crate) static STOP_SAID: AtomicBool = AtomicBool::new(false);

fn main() {
    crate::fault_log::enable();
    stop_signals::install_stop_signals();
    STARTED.get_or_init(std::time::Instant::now);
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = verbs::dispatch(&args);
    let stopped = cjin_runner::stop_requested();
    let exit = stop_exit::stop_exit(code, stopped);
    if stopped {
        if let Some(line) = stop_said::stop_said(0) {
            let repeat = if exit == 5 { " Repeat the same command." } else { "" };
            eprintln!("{line}{repeat}");
        }
    }
    std::process::exit(exit);
}
