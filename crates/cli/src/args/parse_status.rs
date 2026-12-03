use super::{level_value::level_value, option_error::option_error, time_value::time_value, StatusArgs, UsageError};

/// `ccjin status`'s words after the verb.
pub(crate) fn parse_status(words: &[String]) -> Result<StatusArgs, UsageError> {
    let mut args = StatusArgs::default();
    let mut rest = words.iter();
    while let Some(word) = rest.next() {
        match word.as_str() {
            "--json" => args.json = true,
            "--anywhere" => args.anywhere = true,
            "--flaky-ok" => args.flaky_ok = true,
            // `--here`, which `--anywhere` replaced, is still accepted and changes nothing (spec s6).
            "--here" => {}
            w if w == "--level" || w.starts_with("--level=") => {
                args.level = Some(level_value(w, &mut rest, "status")?)
            }
            w if w == "--max-age" || w.starts_with("--max-age=") => {
                args.max_age_ms = Some(time_value("--max-age", w, &mut rest, "status")?)
            }
            w if w.starts_with('-') => return Err(option_error(w, "status")),
            _ => args.selectors.push(word.clone()),
        }
    }
    Ok(args)
}
