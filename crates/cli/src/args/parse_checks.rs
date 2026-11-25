use super::{option_error::option_error, ChecksArgs, UsageError};

/// `ccjin checks`'s words after the verb: `--json` only.
pub(crate) fn parse_checks(words: &[String]) -> Result<ChecksArgs, UsageError> {
    let mut args = ChecksArgs::default();
    for word in words {
        match word.as_str() {
            "--json" => args.json = true,
            w if w.starts_with('-') => return Err(option_error(w, "checks")),
            _ => {
                return Err(UsageError {
                    what: "ccjin checks takes no argument".to_string(),
                    fix: "ccjin checks".to_string(),
                })
            }
        }
    }
    Ok(args)
}
