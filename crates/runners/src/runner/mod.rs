//! The runner seam (spec s10): the shape every runner fills in, one `const RUNNER: Runner` in its own folder, read
//! through the registry `Reader::runner`.

mod build_seconds;
mod named_command;
mod probe_plan;
mod reach_command;
mod read_run;
mod read_times;
mod run_left;
#[allow(clippy::module_inception)] // the file is named after its one symbol, `Runner`, as every file in this crate is
mod runner;
mod version_probe;
mod versions;
mod way_finding;

pub(crate) use probe_plan::ProbePlan;
pub(crate) use run_left::RunLeft;
pub(crate) use runner::Runner;
pub(crate) use version_probe::VersionProbe;
