use std::process::ExitStatus;
use std::time::Duration;

pub struct Ended {
    pub status: Option<ExitStatus>,
    pub stdout: String,
    pub stderr: String,
    pub limit: Duration,
    pub bounded: bool,
    pub held: bool,
    pub stopped: bool,
}

impl Ended {
    pub(crate) fn from_drained(
        program: &str, status: Option<ExitStatus>, stopped: bool, drained: crate::Drained, limit: Duration, bounded: bool,
    ) -> Self {
        let held = drained.held && status.is_some();
        if held {
            crate::held_open(program);
        }
        Self {
            status,
            stdout: String::from_utf8_lossy(&drained.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&drained.stderr).into_owned(),
            limit,
            bounded,
            held,
            stopped,
        }
    }
}
