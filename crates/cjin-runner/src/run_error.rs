use crate::{Ending, MetFault, TestRun};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunError {
    pub ending: Ending,
    pub kept: Vec<Option<TestRun>>,
    pub faults: Vec<MetFault>,
    pub started: bool,
}

mod fatal_line;
mod file_not_found;
mod from_ending;
mod from_run_fault;
mod from_string;
mod gone;
mod no_result;
mod unfinished;
mod unknown;
mod with_fault;
mod with_kept;
