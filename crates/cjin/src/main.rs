mod answer;
mod answered;
#[cfg(test)]
mod answered_tests;
mod call_elapsed;
mod context;
mod ending_given;
#[cfg(test)]
mod ending_given_tests;
mod ending_kept;
#[cfg(test)]
mod ending_kept_tests;
mod error_exit;
#[cfg(test)]
mod error_exit_tests;
mod exe_digest;
mod fault_ending;
mod head_commit;
#[cfg(test)]
mod head_commit_tests;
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
mod prune_saved;
#[cfg(test)]
mod prune_saved_tests;
mod refusal_fault;
#[cfg(test)]
mod refusal_fault_tests;
mod removal_findings;
mod repeat_said;
mod run_with;
mod runners;
mod save_failed;
mod stop_exit;
#[cfg(test)]
mod stop_exit_tests;
mod stop_line;
#[cfg(test)]
mod stop_line_tests;
mod stop_said;
mod stop_signals;
mod store_call;
mod store_not_ready;
mod store_not_ready_nothing_run;
mod store_opened;
mod ting_refusal;
#[cfg(test)]
mod ting_refusal_tests;
mod told_finding;
#[cfg(test)]
mod told_finding_tests;
mod told_stop;
#[cfg(test)]
mod told_stop_tests;
mod tool_fault;
mod tool_fault_log;
#[cfg(test)]
mod tool_fault_tests;
mod unusable_reason;
mod unwritten;
mod verbs;
mod wait_written;
#[cfg(test)]
mod wait_written_tests;
mod with_call;
#[cfg(test)]
mod with_call_tests;
mod with_joined_runners;
mod with_prune_context;
#[cfg(test)]
mod with_prune_context_tests;
mod with_store;
mod worktree_unresolved;
#[cfg(test)]
mod worktree_unresolved_tests;
mod write_whole;
#[cfg(test)]
mod write_whole_tests;

use std::sync::atomic::AtomicBool;

pub(crate) static STARTED: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
pub(crate) static STOP_SAID: AtomicBool = AtomicBool::new(false);
pub(crate) static SAVE_LOST: AtomicBool = AtomicBool::new(false);

fn main() {
    if std::env::var_os("CJIN_RUSTC_ROUTE").is_some() {
        std::process::exit(cjin_runner_cargo::route_rustc(std::env::args_os().collect()));
    }
    stop_signals::install_stop_signals();
    STARTED.get_or_init(std::time::Instant::now);
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = verbs::caught(|| verbs::dispatch(&args));
    let stopped = cjin_runner::stop_requested();
    let exit = stop_exit::stop_exit(code, stopped);
    if stopped {
        if let Some(line) = stop_said::stop_said(0) {
            eprintln!("{}", if exit == 5 { repeat_said::repeat_said(&line) } else { line });
        }
    }
    tool_fault_log::flush_faults(call_elapsed::call_elapsed());
    std::process::exit(exit);
}
