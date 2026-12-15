use crate::CliTing;
use cjin_ting::TingError;
use std::io::{ErrorKind, Write};
use std::process::{Command, Stdio};

impl CliTing {
    pub(crate) fn run(&self, args: &[&str], changed: Option<&[String]>) -> Result<String, TingError> {
        let mut command = Command::new(&self.program);
        command.args(args).stdout(Stdio::piped()).stderr(Stdio::piped());
        if args.last() == Some(&"-p") {
            command.arg(&self.top);
        }
        if changed.is_some() {
            command.arg("--stdin").stdin(Stdio::piped());
        }
        let mut child = command.spawn().map_err(|error| match error.kind() {
            ErrorKind::NotFound => TingError::NotFound,
            _ => TingError::Other(error.to_string()),
        })?;
        let sent = match (changed, child.stdin.take()) {
            (Some(files), Some(mut input)) => files.iter().try_for_each(|file| writeln!(input, "{file}")),
            _ => Ok(()),
        };
        let output = child.wait_with_output().map_err(|e| TingError::Other(e.to_string()))?;
        if !output.status.success() {
            let message = String::from_utf8_lossy(&output.stderr);
            if message.contains("Ting not initialized in ") {
                return Err(TingError::NoIndex(self.top.clone()));
            }
            return Err(TingError::Other(format!("{}: {}", output.status, message.trim())));
        }
        sent.map_err(|e| TingError::Other(e.to_string()))?;
        String::from_utf8(output.stdout).map_err(|e| TingError::Other(e.to_string()))
    }
}
