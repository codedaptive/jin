use super::{option_error::option_error, time_value::time_value, CleanArgs, UsageError};

/// `ccjin clean`'s words as its options: `--json` and `--older-than <time>` (the last one wins), no selectors.
pub(crate) fn parse_clean(words: &[String]) -> Result<CleanArgs, UsageError> {
    let mut args = CleanArgs::default();
    let mut rest = words.iter();
    while let Some(word) = rest.next() {
        match word.as_str() {
            "--json" => args.json = true,
            w if w == "--older-than" || w.starts_with("--older-than=") => {
                args.older_than_ms = Some(time_value("--older-than", w, &mut rest, "clean")?)
            }
            w if w.starts_with('-') => return Err(option_error(w, "clean")),
            w => {
                return Err(UsageError {
                    what: format!("ccjin clean takes no check or path, not {w}"),
                    fix: "ccjin clean".to_string(),
                })
            }
        }
    }
    Ok(args)
}
