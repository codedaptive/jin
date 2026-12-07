use super::{
    ChecksArgs, CleanArgs, InitArgs, InstallArgs, LearnArgs, ProvenArgs, ReproduceArgs, RunArgs, ShowArgs, StatsArgs, StatusArgs,
    UninstallArgs,
};

/// What the command line asks `ccjin` to do.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Run(RunArgs),
    Status(StatusArgs),
    Proven(ProvenArgs),
    Show(ShowArgs),
    Reproduce(ReproduceArgs),
    Checks(ChecksArgs),
    Init(InitArgs),
    Learn(LearnArgs),
    Install(InstallArgs),
    Uninstall(UninstallArgs),
    Stats(StatsArgs),
    Clean(CleanArgs),
    Help,
    Version,
}
