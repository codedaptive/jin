use super::UsageError;

/// The ref of a `--trust <ref>` or `--trust=<ref>` word; `rest` gives the next word for the spaced form.
/// A next word that starts with `--` is not taken as the ref, so `--trust --json` reports the missing ref
/// instead of trusting a ref named `--json`.
pub(crate) fn trust_value<'a>(
    word: &str,
    rest: &mut impl Iterator<Item = &'a String>,
    verb: &str,
) -> Result<String, UsageError> {
    let reference = match word.strip_prefix("--trust=") {
        Some(inline) => Some(inline.to_string()),
        None => rest.next().filter(|next| !next.starts_with("--")).cloned(),
    };
    match reference {
        Some(reference) if !reference.is_empty() => Ok(reference),
        _ => Err(UsageError {
            what: "--trust needs a value".to_string(),
            fix: format!("tn {verb} --trust <ref>"),
        }),
    }
}
