//! `cjin`: Jin 2.0's command line. Each verb opens the repository's database, does its work and exits with the
//! spec's code (section 11): 0 proven, 1 a test failed, errored or is disputed, 3 refused, 4 Jin cannot run,
//! 5 work remains.

mod context;
mod missing_reads;
mod store_call;
mod with_store;
mod prove;
mod protected_note;
#[cfg(test)]
mod protected_note_tests;
mod runners;
mod ting_refusal;
#[cfg(test)]
mod ting_refusal_tests;
mod verbs;

/// When this process started: `prove --within` counts from here (ruling 49).
pub(crate) static STARTED: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

fn main() {
    STARTED.get_or_init(std::time::Instant::now);
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = verbs::dispatch(&args);
    std::process::exit(code);
}
