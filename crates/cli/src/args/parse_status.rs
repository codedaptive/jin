use super::{
    level_value::level_value, max_age_value::max_age_value, option_error::option_error, trust_value::trust_value,
    StatusArgs, UsageError,
};

/// `tn status`'s words after the verb.
pub(crate) fn parse_status(words: &[String]) -> Result<StatusArgs, UsageError> {
    let mut args = StatusArgs::default();
    let mut rest = words.iter();
    while let Some(word) = rest.next() {
        match word.as_str() {
            "--json" => args.json = true,
            "--here" => args.here = true,
            w if w == "--level" || w.starts_with("--level=") => {
                args.level = Some(level_value(w, &mut rest, "status")?)
            }
            w if w == "--max-age" || w.starts_with("--max-age=") => {
                args.max_age_ms = Some(max_age_value(w, &mut rest, "status")?)
            }
            w if w == "--trust" || w.starts_with("--trust=") => {
                args.trust = Some(trust_value(w, &mut rest, "status")?)
            }
            w if w.starts_with('-') => return Err(option_error(w, "status")),
            _ => args.selectors.push(word.clone()),
        }
    }
    Ok(args)
}
