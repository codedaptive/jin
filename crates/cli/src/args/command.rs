use super::{ChecksArgs, ProvenArgs, RunArgs, StatusArgs};

/// What the command line asks `tn` to do.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Run(RunArgs),
    Status(StatusArgs),
    Proven(ProvenArgs),
    Checks(ChecksArgs),
    Help,
    Version,
}
