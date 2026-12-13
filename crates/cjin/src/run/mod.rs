//! Running one test alone, traced, under a fixed environment (spec sections 3, 5, 8).

mod run_command;
mod run_test;
mod runner_outcome;
mod test_run;
mod traced;
pub use run_command::run_command;
pub use run_test::{run_test, TEST_DEADLINE};
pub use runner_outcome::{cargo_outcome, pytest_outcome};
pub use test_run::TestRun;
pub use traced::traced_with;
