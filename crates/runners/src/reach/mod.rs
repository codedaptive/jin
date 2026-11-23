//! What runners gives cli for a reach run (spec s13 `--reach`): a check's command narrowed to the test files Tessera
//! named (`reach_command`, None when its runner cannot run that set, so the check runs whole), that narrowed run and
//! its tool versions (`run_reach_and_versions`), the one test-file glob cli hands `ts affected --filter`
//! (`reach_filter`), and the files the runner reads by name, a change to which sends the run whole
//! (`reach_unplaced`). Each answers from the check's runner in the registry (`Reader::runner`).

mod reach_command;
mod reach_filter;
mod reach_unplaced;
#[cfg(unix)]
mod run_reach_and_versions;

#[cfg(test)]
mod reach_command_tests;
#[cfg(test)]
mod reach_filter_tests;
#[cfg(test)]
mod reach_unplaced_tests;

pub use reach_command::reach_command;
pub use reach_filter::reach_filter;
pub use reach_unplaced::reach_unplaced;
#[cfg(unix)]
pub use run_reach_and_versions::run_reach_and_versions;
