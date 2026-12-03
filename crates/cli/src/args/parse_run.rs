use super::{level_value::level_value, option_error::option_error, RunArgs, UsageError};

/// `ccjin run`'s words after the verb. `--` ends the options: every word after it is the ad-hoc command.
pub(crate) fn parse_run(words: &[String]) -> Result<RunArgs, UsageError> {
    let mut args = RunArgs::default();
    let mut rest = words.iter();
    while let Some(word) = rest.next() {
        match word.as_str() {
            "--" => args.adhoc = Some(rest.by_ref().cloned().collect()),
            "--json" => args.json = true,
            "--failed" => args.failed = true,
            "--fresh" => args.fresh = true,
            "--sealed" => args.sealed = true,
            "--live" => args.live = true,
            "--anywhere" => args.anywhere = true,
            "--flaky-ok" => args.flaky_ok = true,
            // `--here`, which `--anywhere` replaced, is still accepted and changes nothing (spec s6).
            "--here" => {}
            w if w == "--level" || w.starts_with("--level=") => {
                args.level = Some(level_value(w, &mut rest, "run")?)
            }
            w if w.starts_with('-') => return Err(option_error(w, "run")),
            _ => args.selectors.push(word.clone()),
        }
    }
    match &args.adhoc {
        Some(command) if command.is_empty() => Err(UsageError {
            what: "ccjin run -- needs a command".to_string(),
            fix: "ccjin run -- <command>".to_string(),
        }),
        Some(_) if !args.selectors.is_empty() => Err(UsageError {
            what: "a check and -- <command> cannot be combined".to_string(),
            fix: "ccjin run <check>, or ccjin run -- <command>".to_string(),
        }),
        _ => Ok(args),
    }
}
