mod answer;
mod answered;
#[cfg(test)]
mod answered_tests;
mod call_elapsed;
mod checks_guard;
#[cfg(test)]
mod checks_guard_tests;
mod context;
mod ending_given;
#[cfg(test)]
mod ending_given_tests;
mod ending_kept;
#[cfg(test)]
mod ending_kept_tests;
mod ending_said;
#[cfg(test)]
mod ending_said_tests;
mod error_exit;
#[cfg(test)]
mod error_exit_tests;
mod exe_digest;
mod failed_first;
mod failed_first_runner;
#[cfg(test)]
mod failed_first_tests;
mod fault_ending;
mod fault_line;
#[cfg(test)]
mod fault_line_tests;
mod first_commit;
#[cfg(test)]
mod first_commit_tests;
mod internal_path;
mod look_permit;
#[cfg(test)]
mod look_permit_tests;
mod may_save;
#[cfg(test)]
mod may_save_tests;
mod missing_reads;
mod named_fault;
#[cfg(test)]
mod named_fault_tests;
mod output_deadline;
mod protected_note;
#[cfg(test)]
mod protected_note_tests;
mod prove;
mod prune_ended;
#[cfg(test)]
mod prune_ended_tests;
mod prune_saved;
#[cfg(test)]
mod prune_saved_tests;
mod read_only_refused;
mod refusal_fault;
#[cfg(test)]
mod refusal_fault_tests;
mod removal_findings;
mod run_with;
mod running_build;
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
mod stopped_after_refusal;
mod untagged;
mod finding_line;
mod stopped_line;
#[cfg(test)]
mod stopped_line_tests;
mod store_call;
mod store_not_ready_nothing_run;
mod store_opened;
#[cfg(test)]
mod store_tests;
mod ting_refusal;
#[cfg(test)]
mod ting_refusal_tests;
mod told_finding;
#[cfg(test)]
mod told_finding_tests;
mod repeat_once;
#[cfg(test)]
mod repeat_once_tests;
mod told_repeat;
#[cfg(test)]
mod told_repeat_tests;
mod told_stop;
#[cfg(test)]
mod told_stop_tests;
mod tool_fault;
mod tool_fault_log;
#[cfg(test)]
mod tool_fault_tests;
mod unbuilt_roots;
#[cfg(test)]
mod unbuilt_roots_tests;
mod unusable_reason;
mod unwritten;
mod verbs;
mod wait_written;
#[cfg(test)]
mod wait_written_tests;
mod with_call;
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
pub(crate) static SAVE_STATE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
fn main() {
    if std::env::var_os("CJIN_RUSTC_ROUTE").is_some() {
        std::process::exit(cjin_runner_cargo::route_rustc(std::env::args_os().collect()));
    }
    stop_signals::install_stop_signals();
    STARTED.get_or_init(std::time::Instant::now);
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = verbs::caught(|| {
        cjin_evaluator::watch::sweep_marks(&std::env::temp_dir(), procio::sweep_temp);
        verbs::dispatch(&args)
    });
    let stopped = cjin_runner::stop_requested();
    let exit = stop_exit::stop_exit(code, stopped);
    tool_fault_log::log_on_stderr();
    if stopped {
        if let Some(line) = stopped_line::stopped_line(
            &STOP_SAID,
            exit,
            usize::try_from(cjin_runner::runs_ended()).unwrap_or(usize::MAX),
            SAVE_STATE.get().copied(),
        ) {
            eprintln!("{line}");
        }
    }
    std::process::exit(exit);
}
