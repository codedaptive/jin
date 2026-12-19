use std::process::ExitStatus;

pub(crate) struct GitRun {
    pub status: ExitStatus,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}
