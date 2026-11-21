use super::{ChecksArgs, ProvenArgs, RunArgs, ShowArgs, StatusArgs};

/// What the command line asks `tn` to do.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Run(RunArgs),
    Status(StatusArgs),
    Proven(ProvenArgs),
    Show(ShowArgs),
    Checks(ChecksArgs),
    Help,
    Version,
}
