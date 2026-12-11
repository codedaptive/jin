//! moot: MOOT-aware mode (spec s16). The switch, the events a `run`, `learn` or `reproduce` call met and their
//! content, the trend (each day's summary per repository, and the days already filed), the pause, and the filing
//! itself, one `mootx01 query file_memory` call per memory.
mod check_events;
mod day_summary;
mod days_to_file;
mod event_content;
mod file_into_moot;
mod file_memory;
mod file_memory_args;
mod learn_events;
mod moot_day_line;
mod moot_env;
mod moot_event;
mod moot_paused;
mod moot_switch;
mod reproduce_events;
mod verdict_leaders;

pub use check_events::check_events;
pub use day_summary::day_summary;
pub use days_to_file::days_to_file;
pub use event_content::event_content;
pub use file_into_moot::file_into_moot;
pub use file_memory::file_memory;
pub use file_memory_args::file_memory_args;
pub use learn_events::learn_events;
pub use moot_day_line::moot_day_line;
pub use moot_env::MootEnv;
pub use moot_event::MootEvent;
pub use moot_paused::moot_paused;
pub use moot_switch::moot_switch;
pub use reproduce_events::reproduce_events;
pub use verdict_leaders::verdict_leaders;

#[cfg(test)]
mod check_events_tests;
#[cfg(test)]
mod day_summary_tests;
#[cfg(test)]
mod days_to_file_tests;
#[cfg(test)]
mod event_content_tests;
#[cfg(test)]
mod file_memory_args_tests;
#[cfg(test)]
mod file_memory_tests;
#[cfg(test)]
mod learn_events_tests;
#[cfg(test)]
mod moot_day_line_tests;
#[cfg(test)]
mod moot_paused_tests;
#[cfg(test)]
mod moot_switch_tests;
#[cfg(test)]
mod reproduce_events_tests;
#[cfg(test)]
mod verdict_leaders_tests;
