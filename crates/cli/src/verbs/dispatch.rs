//! dispatch: one parsed command to its verb's answer.
use super::{
    help_text, verb_checks, verb_clean, verb_init, verb_install, verb_learn, verb_proven, verb_reproduce, verb_run,
    verb_show, verb_stats, verb_status, verb_uninstall, Answer,
};
use crate::args::{Command, ReproduceArgs};
use crate::build_id::this_build;
use crate::home::read_state_log;
use crate::seam::Proving;
use std::path::Path;

/// The answer for `cmd`, asking `world` about the repository holding `folder`; install and uninstall read this
/// machine instead, `folder` as their working folder. `session` reaches `ccjin run` alone, which credits its saving
/// to it, or to `folder` with none. `ccjin stats` reads the record of runs and the savings log in the state folder
/// `state` for the window ending at `now_unix`. `ccjin clean` asks `world` to sweep the store of the repository
/// holding `folder`. `ccjin reproduce` keeps cargo's download cache in `cargo-home` under `state`, and with no state
/// folder leaves the run its own cold cache.
pub fn dispatch(
    cmd: &Command,
    world: &dyn Proving,
    folder: &Path,
    state: Option<&Path>,
    session: Option<&str>,
    now_unix: u64,
) -> Answer {
    match cmd {
        Command::Run(args) => verb_run(args, world, folder, session),
        Command::Status(args) => verb_status(args, world, folder),
        Command::Proven(args) => verb_proven(args, world, folder),
        Command::Checks(args) => verb_checks(args, world, folder),
        Command::Init(args) => verb_init(args, world, folder),
        Command::Learn(args) => verb_learn(args, world, folder),
        Command::Show(args) => verb_show(args, world, folder),
        Command::Reproduce(args) => {
            let args = ReproduceArgs { cargo_home: state.map(|state| state.join("cargo-home")), ..args.clone() };
            verb_reproduce(&args, world, folder)
        }
        Command::Install(args) => verb_install(args, folder),
        Command::Uninstall(args) => verb_uninstall(args, folder),
        Command::Stats(a) => verb_stats(
            a,
            read_state_log(state, "runs.jsonl").as_deref(),
            read_state_log(state, "savings.jsonl").as_deref(),
            now_unix,
        ),
        Command::Clean(args) => verb_clean(args, world, folder),
        Command::Help => Answer { stdout: help_text().to_string(), ..Answer::default() },
        Command::Version => {
            Answer { stdout: format!("ccjin {} (build {})\n", env!("CARGO_PKG_VERSION"), this_build()), ..Answer::default() }
        }
    }
}
