//! exit: the fixed exit codes and the next step for each (spec s9).
mod exit_status;
mod exit_status_for;
mod learn_exit;
mod learn_next;
mod next_step;
mod no_match_next;
mod reproduce_exit;

pub use exit_status::ExitStatus;
pub use exit_status_for::exit_status_for;
pub use learn_exit::learn_exit;
pub use learn_next::learn_next;
pub use next_step::next_step;
pub use no_match_next::no_match_next;
pub use reproduce_exit::reproduce_exit;

#[cfg(test)]
mod exit_status_for_tests;
#[cfg(test)]
mod exit_status_tests;
#[cfg(test)]
mod next_step_tests;
#[cfg(test)]
mod no_match_next_tests;
#[cfg(test)]
mod learn_exit_tests;
#[cfg(test)]
mod learn_next_tests;
#[cfg(test)]
mod reproduce_exit_tests;
