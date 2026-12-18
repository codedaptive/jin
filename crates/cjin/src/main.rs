mod context;
mod prove;
mod protected_note;
#[cfg(test)]
mod protected_note_tests;
mod runners;
mod stop_exit;
#[cfg(test)]
mod stop_exit_tests;
mod stop_signals;
mod ting_refusal;
#[cfg(test)]
mod ting_refusal_tests;
mod verbs;

pub(crate) static STARTED: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

use stop_exit::stop_exit;

const STOP_REQUESTED: fn() -> bool = cjin_runner::stop_requested;

fn main() {
    stop_signals::install_stop_signals();
    STARTED.get_or_init(std::time::Instant::now);
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = verbs::dispatch(&args);
    let stopped = STOP_REQUESTED();
    if stopped {
        cjin_ting_cli::end_watched_syncs();
    }
    let exit = stop_exit(code, stopped, "");
    if exit != code {
        eprintln!("cjin: told to stop; what was running was ended. Repeat the same command.");
    }
    std::process::exit(exit);
}
