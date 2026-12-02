use std::iter::Peekable;

use super::UsageError;

/// The fraction a `--tolerance <p>%` or `--tolerance=<p>%` word gives (0.6 for 60%); `rest` gives the next word for
/// the spaced form. `<p>` is a finite number, zero or more, written with `%` so a fraction is never read as a
/// percentage. A next word that starts with `--` is not the value and is left in `rest`, so `--tolerance --json`
/// reports the missing value, as does `--tolerance=`.
pub(crate) fn tolerance_value<'a>(
    word: &str,
    rest: &mut Peekable<impl Iterator<Item = &'a String>>,
) -> Result<f64, UsageError> {
    let value = match word.strip_prefix("--tolerance=") {
        Some(inline) => Some(inline.to_string()),
        None => rest.next_if(|next| !next.starts_with("--")).cloned(),
    }
    .filter(|value| !value.is_empty());
    let fix = "ccjin reproduce <receipt> --tolerance <p>%".to_string();
    let Some(value) = value else {
        return Err(UsageError { what: "--tolerance needs a value".to_string(), fix });
    };
    value
        .strip_suffix('%')
        .and_then(|number| number.parse::<f64>().ok())
        .filter(|p| p.is_finite() && *p >= 0.0)
        .map(|p| p / 100.0)
        .ok_or_else(|| UsageError { what: format!("--tolerance takes a percentage such as 60%, not {value}"), fix })
}
