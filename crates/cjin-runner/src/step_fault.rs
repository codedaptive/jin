use crate::{MetFault, RunFault};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepFault {
    Run(RunFault),
    Tool(MetFault),
}

mod from_run;
mod from_met;
mod from_string;
mod into_listing;
mod into_run;
