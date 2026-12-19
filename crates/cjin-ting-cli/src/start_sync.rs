use crate::CliTing;
use cjin_ting::TingError;
use std::io::ErrorKind;
use std::process::{Child, Command, Stdio};

impl CliTing {
    pub(crate) fn start_sync(&self) -> Result<Child, TingError> {
        if cjin_runner::stop_requested() {
            return Err(crate::told_to_stop::told_to_stop(&["sync"]));
        }
        let mut command = Command::new(&self.program);
        command.arg("sync").arg(&self.top)
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        cjin_runner::own_group(&mut command).spawn().map_err(|error| match error.kind() {
            ErrorKind::NotFound => TingError::NotFound,
            _ => TingError::Other(error.to_string()),
        })
    }
}
