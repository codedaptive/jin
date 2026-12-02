//! `Watch::default`: the spec's watch settings.

use std::path::PathBuf;

use super::Watch;

impl Default for Watch {
    /// The watch settings of `procio::RunSpec::new` (spec s11: a 600 s hang window, 15 s grace, no pass-through),
    /// taken from it so procio stays the one place they are written.
    fn default() -> Self {
        let spec = procio::RunSpec::new(procio::Cmd::new(""), PathBuf::new());
        Watch {
            hang_window: spec.hang_window,
            tick: spec.tick,
            kill_grace: spec.kill_grace,
            alive_every: spec.alive_every,
            pass_through: spec.pass_through,
        }
    }
}
