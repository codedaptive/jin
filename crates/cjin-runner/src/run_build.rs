use std::{process::Command, time::Instant};

pub fn run_build(command: &mut Command, reason: &str, end: Option<Instant>) -> Result<String, String> {
    let what = std::iter::once(command.get_program()).chain(command.get_args())
        .map(|part| part.to_string_lossy().into_owned()).collect::<Vec<_>>().join(" ");
    crate::run_bounded(command, end).map_err(|e| format!("4:{e}"))?.build_output(&what, reason)
}
