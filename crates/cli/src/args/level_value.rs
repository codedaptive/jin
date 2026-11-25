use super::UsageError;

/// The label of a `--level <label>` or `--level=<label>` word; `rest` gives the next word for the spaced form.
/// A next word that starts with `--` is not taken as the label, so `--level --json` reports the missing label
/// instead of selecting a level named `--json`.
pub(crate) fn level_value<'a>(
    word: &str,
    rest: &mut impl Iterator<Item = &'a String>,
    verb: &str,
) -> Result<String, UsageError> {
    let label = match word.strip_prefix("--level=") {
        Some(inline) => Some(inline.to_string()),
        None => rest.next().filter(|next| !next.starts_with("--")).cloned(),
    };
    match label {
        Some(label) if !label.is_empty() => Ok(label),
        _ => Err(UsageError {
            what: "--level needs a value".to_string(),
            fix: format!("ccjin {verb} --level <label>"),
        }),
    }
}
