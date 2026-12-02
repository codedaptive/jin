use super::{option_error::option_error, LearnArgs, UsageError};

/// `ccjin learn`'s words after the verb: `--json`, and every word not starting with `-` a selector, in order.
pub(crate) fn parse_learn(words: &[String]) -> Result<LearnArgs, UsageError> {
    let mut args = LearnArgs::default();
    for word in words {
        match word.as_str() {
            "--json" => args.json = true,
            w if w.starts_with('-') => return Err(option_error(w, "learn")),
            w => args.selectors.push(w.to_string()),
        }
    }
    Ok(args)
}
