use std::process::Command;

use super::run::run;

pub(crate) fn powershell(script: &str) -> Result<String, String> {
    let script = format!("$ErrorActionPreference = 'Stop'; {script}");
    run(Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", script.as_str()]))
}
