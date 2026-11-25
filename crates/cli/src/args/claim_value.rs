use super::{ClaimArg, UsageError};

/// The claim `--claim` gives, read as the line a measure prints: `<name>=<value>` or `<name>=<value> <unit>`. The
/// name is the text before the first `=`, with no whitespace; the value runs to the first whitespace and is a
/// finite number; the unit is the rest.
pub(crate) fn claim_value(text: &str) -> Result<ClaimArg, UsageError> {
    let text = text.trim();
    let refused = || UsageError {
        what: format!("--claim takes <name>=<value>, not {text}"),
        fix: "ccjin reproduce --check <id> --at <commit> --claim <name>=<value>".to_string(),
    };
    let (name, after) = text.split_once('=').ok_or_else(refused)?;
    if name.is_empty() || name.contains(char::is_whitespace) {
        return Err(refused());
    }
    let (value, unit) = after.split_once(char::is_whitespace).unwrap_or((after, ""));
    let value = value.parse::<f64>().ok().filter(|v| v.is_finite()).ok_or_else(refused)?;
    let unit = unit.trim();
    Ok(ClaimArg {
        name: name.to_string(),
        value,
        unit: (!unit.is_empty()).then(|| unit.to_string()),
    })
}
