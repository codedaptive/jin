use super::{option_error::option_error, ShowArgs, UsageError};

/// `ccjin show`'s words after the verb: exactly one receipt id or check, passed through as written. `--log` and
/// `--tests` each replace the facts, so the two together are refused once the target is known to be one.
pub(crate) fn parse_show(words: &[String]) -> Result<ShowArgs, UsageError> {
    let mut args = ShowArgs::default();
    let mut targets = Vec::new();
    for word in words {
        match word.as_str() {
            "--log" => args.log = true,
            "--json" => args.json = true,
            "--tests" => args.tests = true,
            "--anywhere" => args.anywhere = true,
            w if w.starts_with('-') => return Err(option_error(w, "show")),
            _ => targets.push(word.clone()),
        }
    }
    let target = match targets.as_slice() {
        [target] => target.clone(),
        [] => return Err(usage("ccjin show needs a receipt id or a check", "ccjin status names each check's receipt")),
        _ => return Err(usage("ccjin show takes one receipt id or check", "ccjin show <receipt-id or check>")),
    };
    if args.log && args.tests {
        return Err(usage("--log and --tests cannot be combined", "ccjin show <receipt-id or check> --tests"));
    }
    Ok(ShowArgs { target, ..args })
}

fn usage(what: &str, fix: &str) -> UsageError {
    UsageError { what: what.to_string(), fix: fix.to_string() }
}
