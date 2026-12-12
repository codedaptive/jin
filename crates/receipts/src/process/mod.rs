mod is_ancestor;
mod may_be_parent;
#[cfg(test)]
mod may_be_parent_tests;
#[cfg(target_os = "macos")]
mod parent_from_reads;
#[cfg(all(test, target_os = "macos"))]
mod parent_from_reads_tests;
mod parent_pid;
mod process_alive;
mod process_started;

pub(crate) use is_ancestor::is_ancestor;
use parent_pid::parent_pid;
pub use process_alive::process_alive;
pub(crate) use process_started::process_started;

#[cfg(test)]
#[path = "is_ancestor_tests.rs"]
mod is_ancestor_integration;
#[cfg(test)]
#[path = "parent_pid_tests.rs"]
mod parent_pid_integration;
#[cfg(test)]
#[path = "process_alive_tests.rs"]
mod process_alive_integration;
#[cfg(test)]
#[path = "process_started_tests.rs"]
mod process_started_integration;
