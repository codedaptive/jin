//! A tool's version, as a declaration row's value.

use std::process::Command;

/// The first line `command` prints (stdout, else stderr), for a `version:<command>` row: `rustc -vV`,
/// `python3 --version`. `-` when it cannot run.
pub(super) fn version_of(command: &str) -> String {
    let mut words = command.split_whitespace();
    let Some(program) = words.next() else {
        return "-".to_string();
    };
    match Command::new(program).args(words).output() {
        Ok(output) => {
            let text = if output.stdout.is_empty() { output.stderr } else { output.stdout };
            String::from_utf8_lossy(&text).lines().take(3).collect::<Vec<_>>().join(" | ")
        }
        Err(_) => "-".to_string(),
    }
}
