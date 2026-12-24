#![cfg(unix)]
use std::{fs, path::PathBuf, process::{Command, ExitStatus, Stdio}};

pub struct ScratchInit {
    pub(super) command: Command,
    pub(super) stderr: PathBuf,
}

impl ScratchInit {
    pub fn run(mut self) -> std::io::Result<(ExitStatus, String)> {
        let file = fs::File::create(&self.stderr)?;
        let status = self.command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::from(file)).status()?;
        Ok((status, String::from_utf8_lossy(&fs::read(&self.stderr)?).into_owned()))
    }
}
