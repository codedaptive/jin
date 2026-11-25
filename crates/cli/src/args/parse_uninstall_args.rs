use super::{option_error::option_error, UninstallArgs, UsageError};

/// `ccjin uninstall`'s words after the verb: `--json` only; any other option, or any other word, is a usage error.
pub fn parse_uninstall_args(words: &[String]) -> Result<UninstallArgs, UsageError> {
    let mut args = UninstallArgs::default();
    for word in words {
        match word.as_str() {
            "--json" => args.json = true,
            w if w.starts_with('-') => return Err(option_error(w, "uninstall")),
            w => {
                return Err(UsageError {
                    what: format!("unexpected argument {w} for ccjin uninstall"),
                    fix: "ccjin help".to_string(),
                })
            }
        }
    }
    Ok(args)
}
