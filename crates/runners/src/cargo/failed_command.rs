use crate::run::tool_at;

/// Programs that start the program a later word names, each read by `launched_at`: `rustup run stable cargo test`,
/// `env X=1 cargo test`.
pub(super) const LAUNCHERS: &[&str] = &["env", "rustup"];

/// The check's `run` words narrowed to the named tests (spec s20 item 11, `--failed`), or None when no test is
/// named or the run does not start cargo; None runs the check whole. The run starts cargo when its program is cargo
/// (`cargo +nightly test`) or the word one of `LAUNCHERS` starts is cargo (`tool_at`). Under any other program
/// (`make test`, `just test`, `env make cargo test`) the names and `--exact` would be that program's arguments, so
/// the run is run whole.
/// The names go after `--`, added when `run` has none, followed by `--exact` so a name matches only its own
/// test, unless `run` already passes `--exact` after `--`. Words `run` already has after `--`
/// (`cargo test`'s `--test-threads=1`) are kept. `cargo test` and `cargo nextest run` both take filters and
/// `--exact` there; nextest takes `-j`/`--test-threads` before `--`, not after.
pub fn failed_command(run: &[String], names: &[String]) -> Option<Vec<String>> {
    if names.is_empty() {
        return None;
    }
    tool_at(run, "cargo", |name| LAUNCHERS.contains(&name))?;
    let after_separator = run.iter().position(|word| word == "--").map(|index| &run[index + 1..]);
    let mut words = run.to_vec();
    if after_separator.is_none() {
        words.push("--".to_string());
    }
    words.extend(names.iter().cloned());
    if !after_separator.is_some_and(|after| after.iter().any(|word| word == "--exact")) {
        words.push("--exact".to_string());
    }
    Some(words)
}
