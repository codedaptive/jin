mod answer;
mod answered;
#[cfg(test)]
mod answered_tests;
mod context;
mod missing_reads;
mod output_deadline;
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
mod unwritten;
mod verbs;
mod wait_written;
#[cfg(test)]
mod wait_written_tests;
mod write_whole;
#[cfg(test)]
mod write_whole_tests;

pub(crate) static STARTED: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

fn main() {
    STARTED.get_or_init(std::time::Instant::now);
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = verbs::dispatch(&args);
    std::process::exit(code);
}
