use std::path::PathBuf;
use std::time::Duration;

use crate::run_spec::RunSpec;
use crate::Cmd;

const HANG_WINDOW: Duration = Duration::from_secs(600);
const TICK: Duration = Duration::from_secs(1);
const ALIVE_EVERY: Duration = Duration::from_secs(60);

impl RunSpec {
    pub fn new(cmd: Cmd, log: PathBuf) -> Self {
        RunSpec {
            cmd,
            log,
            stderr_log: None,
            limit: None,
            hang_window: HANG_WINDOW,
            tick: TICK,
            alive_every: Some(ALIVE_EVERY),
            pass_through: false,
        }
    }
}
