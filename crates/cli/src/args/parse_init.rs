use super::{option_error::option_error, InitArgs, UsageError};

/// `ccjin init`'s words after the verb: `--json` and `--no-learn`, in any order.
pub(crate) fn parse_init(words: &[String]) -> Result<InitArgs, UsageError> {
    let mut args = InitArgs::default();
    for word in words {
        match word.as_str() {
            "--json" => args.json = true,
            "--no-learn" => args.no_learn = true,
            w if w.starts_with('-') => return Err(option_error(w, "init")),
            _ => {
                return Err(UsageError {
                    what: "ccjin init takes no argument".to_string(),
                    fix: "ccjin init".to_string(),
                })
            }
        }
    }
    Ok(args)
}
