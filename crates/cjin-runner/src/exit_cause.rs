use std::process::ExitStatus;

pub(crate) fn exit_cause(status: &ExitStatus) -> String {
    match status.code() {
        Some(code) => format!("exited with {code}"),
        None => status.to_string(),
    }
}
