mod is_ancestor;
mod process_alive;
mod process_started;

pub use is_ancestor::is_ancestor;
pub use process_alive::process_alive;
pub(crate) use process_started::process_started;

#[cfg(test)]
#[path = "is_ancestor_tests.rs"]
mod is_ancestor_integration;
#[cfg(test)]
#[path = "process_alive_tests.rs"]
mod process_alive_integration;
#[cfg(test)]
#[path = "process_started_tests.rs"]
mod process_started_integration;
