use std::path::PathBuf;
use std::time::Duration;

use crate::Cmd;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunSpec {
    pub cmd: Cmd,
    pub log: PathBuf,
    pub stderr_log: Option<PathBuf>,
    pub limit: Option<Duration>,
    pub hang_window: Duration,
    pub tick: Duration,
    pub alive_every: Option<Duration>,
    pub pass_through: bool,
}
