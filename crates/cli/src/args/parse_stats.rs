use super::{option_error::option_error, time_value::time_value, StatsArgs, UsageError};

/// `ccjin stats`'s words as its options: `--json` and `--since <time>` (the last one wins), no selectors.
pub(crate) fn parse_stats(words: &[String]) -> Result<StatsArgs, UsageError> {
    let mut args = StatsArgs::default();
    let mut rest = words.iter();
    while let Some(word) = rest.next() {
        match word.as_str() {
            "--json" => args.json = true,
            w if w == "--since" || w.starts_with("--since=") => {
                args.since_ms = Some(time_value("--since", w, &mut rest, "stats")?)
            }
            w if w.starts_with('-') => return Err(option_error(w, "stats")),
            w => {
                return Err(UsageError {
                    what: format!("ccjin stats takes no check or path, not {w}"),
                    fix: "ccjin stats".to_string(),
                })
            }
        }
    }
    Ok(args)
}
