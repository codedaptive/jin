//! exit: the fixed exit codes and the next step for each (spec s9).
mod exit_status;
mod exit_status_for;
mod next_step;

pub use exit_status::ExitStatus;
pub use exit_status_for::exit_status_for;
pub use next_step::next_step;

#[cfg(test)]
mod exit_status_for_tests;
#[cfg(test)]
mod exit_status_tests;
#[cfg(test)]
mod next_step_tests;
