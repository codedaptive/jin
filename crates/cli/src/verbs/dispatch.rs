//! dispatch: one parsed command to its verb's answer.
use super::{
    help_text, verb_checks, verb_init, verb_install, verb_proven, verb_reproduce, verb_run, verb_show, verb_status,
    verb_uninstall, Answer,
};
use crate::args::Command;
use crate::build_id::this_build;
use crate::seam::Proving;
use std::path::Path;

/// The answer for `cmd`, asking `world` about the repository holding `folder`; install and uninstall read this
/// machine instead, `folder` as their working folder. `session` reaches `ccjin run` alone, which credits its saving
/// to it.
pub fn dispatch(cmd: &Command, world: &dyn Proving, folder: &Path, session: Option<&str>) -> Answer {
    match cmd {
        Command::Run(args) => verb_run(args, world, folder, session),
        Command::Status(args) => verb_status(args, world, folder),
        Command::Proven(args) => verb_proven(args, world, folder),
        Command::Checks(args) => verb_checks(args, world, folder),
        Command::Init(args) => verb_init(args, world, folder),
        Command::Show(args) => verb_show(args, world, folder),
        Command::Reproduce(args) => verb_reproduce(args, world, folder),
        Command::Install(args) => verb_install(args, folder),
        Command::Uninstall(args) => verb_uninstall(args, folder),
        Command::Help => Answer { stdout: help_text().to_string(), ..Answer::default() },
        Command::Version => {
            Answer { stdout: format!("ccjin {} (build {})\n", env!("CARGO_PKG_VERSION"), this_build()), ..Answer::default() }
        }
    }
}
