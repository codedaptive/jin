use std::process::ExitStatus;

#[derive(Debug)]
pub struct GitRun {
    pub status: ExitStatus,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}
