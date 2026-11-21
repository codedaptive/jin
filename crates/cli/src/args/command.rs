use super::{ChecksArgs, InstallArgs, ProvenArgs, RunArgs, ShowArgs, StatusArgs, UninstallArgs};

/// What the command line asks `tn` to do.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Run(RunArgs),
    Status(StatusArgs),
    Proven(ProvenArgs),
    Show(ShowArgs),
    Checks(ChecksArgs),
    Install(InstallArgs),
    Uninstall(UninstallArgs),
    Help,
    Version,
}
