use crate::CliTing;
use cjin_ting::TingError;
use std::io::ErrorKind;
use std::process::{Child, Stdio};

impl CliTing {
    pub(crate) fn start_verb(&self, verb: &str) -> Result<(Child, cjin_runner::Family), TingError> {
        crate::refuse_after_stop::refuse_after_stop(&[verb])?;
        let cmd = procio::Cmd {
            args: vec![verb.into(), self.top.as_os_str().to_owned()],
            ..procio::Cmd::new(&self.program)
        };
        let mut command = procio::command_for(&cmd, None, &[], cfg!(unix));
        command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        cjin_runner::held_spawn(&mut command).map_err(|error| match error.kind() {
            ErrorKind::NotFound => TingError::NotFound,
            _ => TingError::Other(error.to_string()),
        })
    }
}
