use super::UsageError;

/// The age in milliseconds of a `--max-age <time>` or `--max-age=<time>` word; `rest` gives the next word for the
/// spaced form. `<time>` is a positive whole number and one unit: `s`, `m`, `h` or `d`. A next word that starts
/// with `--` is not taken as the value, so `--max-age --json` reports the missing value, as does `--max-age=`.
pub(crate) fn max_age_value<'a>(
    word: &str,
    rest: &mut impl Iterator<Item = &'a String>,
    verb: &str,
) -> Result<u64, UsageError> {
    let value = match word.strip_prefix("--max-age=") {
        Some(inline) => Some(inline.to_string()),
        None => rest.next().filter(|next| !next.starts_with("--")).cloned(),
    }
    .filter(|value| !value.is_empty());
    let fix = format!("ccjin {verb} --max-age 1h");
    let Some(value) = value else {
        return Err(UsageError { what: "--max-age needs a value".to_string(), fix });
    };
    millis(&value).ok_or_else(|| UsageError {
        what: format!("--max-age takes a number and a unit (s, m, h or d), not {value}"),
        fix,
    })
}

/// `90s`, `30m`, `1h`, `2d` in milliseconds; `None` for anything else, zero, or a value past `u64`.
fn millis(value: &str) -> Option<u64> {
    let split = value.len().checked_sub(1)?;
    let (number, unit) = value.split_at_checked(split)?;
    let unit_ms: u64 = match unit {
        "s" => 1_000,
        "m" => 60_000,
        "h" => 3_600_000,
        "d" => 86_400_000,
        _ => return None,
    };
    if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    number.parse::<u64>().ok().filter(|n| *n > 0)?.checked_mul(unit_ms)
}
