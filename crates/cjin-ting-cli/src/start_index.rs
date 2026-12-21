use crate::CliTing;
use cjin_ting::TingError;
use std::io::ErrorKind;
use std::process::{Child, Stdio};

impl CliTing {
    pub(crate) fn start_index(&self) -> Result<Child, TingError> {
        crate::refuse_after_stop::refuse_after_stop(&["index"])?;
        let mut command = crate::ting_command::ting_command(&self.program);
        command.arg("index").arg(&self.top)
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        command.spawn().map_err(|error| match error.kind() {
            ErrorKind::NotFound => TingError::NotFound,
            _ => TingError::Other(error.to_string()),
        })
    }
}
