//! Reads a measure's `numbers`: the named numbers its run prints, each with an optional limit (spec s15).

use std::borrow::Cow;

use toml::de::{DeTable, DeValue};
use toml::Spanned;

use crate::unknown_keys::unknown_keys;
use crate::value_error::ValueError;
use crate::{Kind, MeasureNumber};

/// The numbers `table` names, in file order, for a check of `kind`; each problem is pushed onto `errors`. A measure
/// must name at least one (an error at `kind_at`, the `kind` value); any other kind must name none.
pub(crate) fn read_numbers(
    table: &DeTable<'_>,
    kind: Kind,
    kind_at: usize,
    errors: &mut Vec<ValueError>,
) -> Vec<MeasureNumber> {
    match (kind, table.get_key_value("numbers")) {
        (Kind::Measure, Some((_, value))) => read_names(value, kind_at, errors),
        (Kind::Measure, None) => {
            errors.push(no_numbers(kind_at));
            Vec::new()
        }
        (_, Some((key, _))) => {
            errors.push(ValueError {
                at: key.span().start,
                what: "`numbers` is only for a measure".to_string(),
                fix: "remove it, or set kind = \"measure\"".to_string(),
            });
            Vec::new()
        }
        (_, None) => Vec::new(),
    }
}

fn no_numbers(kind_at: usize) -> ValueError {
    ValueError {
        at: kind_at,
        what: "a measure names no numbers".to_string(),
        fix: "add numbers = { <name> = {} }, with min or max for a limit".to_string(),
    }
}

fn read_names(value: &Spanned<DeValue<'_>>, kind_at: usize, errors: &mut Vec<ValueError>) -> Vec<MeasureNumber> {
    let Some(names) = value.get_ref().as_table() else {
        errors.push(ValueError {
            at: value.span().start,
            what: "`numbers` is not a table of names".to_string(),
            fix: "write numbers = { <name> = {} }".to_string(),
        });
        return Vec::new();
    };
    if names.is_empty() {
        errors.push(no_numbers(kind_at));
    }
    // The parsed table keeps its keys sorted; their spans give the order they were written in.
    let mut entries: Vec<_> = names.iter().collect();
    entries.sort_by_key(|(key, _)| key.span().start);
    entries.into_iter().filter_map(|(key, entry)| read_number(key, entry, errors)).collect()
}

/// One named number, or `None` when any of its problems were pushed.
fn read_number(
    key: &Spanned<Cow<'_, str>>,
    entry: &Spanned<DeValue<'_>>,
    errors: &mut Vec<ValueError>,
) -> Option<MeasureNumber> {
    let name: &str = key.get_ref();
    let before = errors.len();
    // The run prints `name=value unit`, so a name with a space or `=` could never be read back.
    if name.is_empty() || name.contains(|c: char| c.is_whitespace() || c == '=') {
        errors.push(ValueError {
            at: key.span().start,
            what: format!("`{name}` cannot be a number's name"),
            fix: "name it with no spaces and no `=`, as the run prints name=value unit".to_string(),
        });
    }
    let Some(limits) = entry.get_ref().as_table() else {
        errors.push(ValueError {
            at: entry.span().start,
            what: format!("the limits of `{name}` are not a table"),
            fix: format!("write {name} = {{ min = ..., max = ... }}, or {name} = {{}}"),
        });
        return None;
    };
    errors.extend(unknown_keys(limits, &["min", "max"]));
    let min = read_limit(limits, "min", name, errors);
    let max = read_limit(limits, "max", name, errors);
    if let (Some(low), Some(high), Some(min_value)) = (min, max, limits.get("min")) {
        if low > high {
            errors.push(ValueError {
                at: min_value.span().start,
                what: format!("the min of `{name}` is above its max"),
                fix: "make min at most max".to_string(),
            });
        }
    }
    (errors.len() == before).then(|| MeasureNumber { name: name.to_string(), min, max })
}

/// The finite number `bound` holds in `limits`, if it is set; an integer is read as a float.
fn read_limit(limits: &DeTable<'_>, bound: &str, name: &str, errors: &mut Vec<ValueError>) -> Option<f64> {
    let value = limits.get(bound)?;
    let number = match value.get_ref() {
        DeValue::Integer(i) => i64::from_str_radix(i.as_str(), i.radix()).ok().map(|n| n as f64),
        DeValue::Float(f) => f.as_str().parse::<f64>().ok(),
        _ => None,
    }
    .filter(|n| n.is_finite());
    if number.is_none() {
        errors.push(ValueError {
            at: value.span().start,
            what: format!("the {bound} of `{name}` is not a number"),
            fix: format!("write {bound} = 40 or {bound} = 0.5, a finite number"),
        });
    }
    number
}

#[cfg(test)]
#[path = "read_numbers_tests.rs"]
mod read_numbers_tests;
