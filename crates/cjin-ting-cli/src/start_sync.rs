use crate::CliTing;
use cjin_ting::TingError;
use std::io::ErrorKind;
use std::process::{Child, Command, Stdio};

impl CliTing {
    pub(crate) fn start_sync(&self) -> Result<(Child, cjin_runner::Family), TingError> {
        crate::refuse_after_stop::refuse_after_stop(&["sync"])?;
        let mut command = Command::new(&self.program);
        command.arg("sync").arg(&self.top)
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        cjin_runner::held_spawn(&mut command).map_err(|error| match error.kind() {
            ErrorKind::NotFound => TingError::NotFound,
            _ => TingError::Other(error.to_string()),
        })
    }
}
