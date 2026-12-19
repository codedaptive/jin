use std::process::ExitStatus;
use std::time::Duration;

pub struct Ended {
    pub status: Option<ExitStatus>,
    pub stdout: String,
    pub stderr: String,
    pub limit: Duration,
    pub bounded: bool,
    pub stopped: bool,
}
