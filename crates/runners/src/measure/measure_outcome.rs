//! `measure_outcome`: a plain measure's outcome from the numbers its run printed (spec s15).

use checks::MeasureNumber;
use receipts::{Outcome, Verdict};

use super::PrintedNumber;

/// The outcome of a measure's run that exited, from `outcome` (the run read as a command: its exit code and
/// `broken_when` phrases), its logged `output` and the numbers the check names, and the named numbers it printed
/// with a value that is a number, in `named` order.
///
/// A number is a line, trimmed, `name=value unit`: the name is the text before the first `=`, not empty and with no
/// whitespace; the value is the text after it up to the first whitespace, and the unit the rest, trimmed. A named
/// number's first such line is its. Other lines, and numbers the check does not name, are ignored.
///
/// The first that holds decides: a `broken` outcome stays as it is; a named number not printed is `broken`, naming
/// every one missing; a value that does not read as a finite number is `broken`, naming it and the text printed; a
/// value below its `min` or above its `max` is `failed`, naming the number, its value and the limit; otherwise
/// `outcome` stands. The exit code is always `outcome`'s.
pub(crate) fn measure_outcome(
    outcome: Outcome,
    output: &str,
    named: &[MeasureNumber],
) -> (Outcome, Vec<PrintedNumber>) {
    let printed: Vec<Option<(&str, &str)>> =
        named.iter().map(|number| output.lines().find_map(|line| printed_as(line, &number.name))).collect();
    let numbers: Vec<PrintedNumber> = named
        .iter()
        .zip(&printed)
        .filter_map(|(number, printed)| {
            let (value, unit) = (*printed)?;
            Some(PrintedNumber { name: number.name.clone(), value: finite(value)?, unit: unit.to_string() })
        })
        .collect();
    if outcome.verdict == Verdict::Broken {
        return (outcome, numbers);
    }
    match measure_reason(named, &printed, &numbers) {
        Some((verdict, reason)) => (Outcome { verdict, reason, exit_code: outcome.exit_code }, numbers),
        None => (outcome, numbers),
    }
}

/// The verdict and reason the printed numbers give, when they decide one: a number missing, then a value that is not
/// a number, then a number past its limit. `printed` holds each named number's value and unit as printed, and
/// `numbers` those that read as numbers.
fn measure_reason(
    named: &[MeasureNumber],
    printed: &[Option<(&str, &str)>],
    numbers: &[PrintedNumber],
) -> Option<(Verdict, String)> {
    let missing: Vec<&str> =
        named.iter().zip(printed).filter(|(_, printed)| printed.is_none()).map(|(n, _)| n.name.as_str()).collect();
    if !missing.is_empty() {
        return Some((Verdict::Broken, format!("the run printed no {}", missing.join(", "))));
    }
    let not_number = named.iter().zip(printed).find_map(|(number, printed)| {
        printed.filter(|(value, _)| finite(value).is_none()).map(|(value, _)| (number, value))
    });
    if let Some((number, value)) = not_number {
        return Some((Verdict::Broken, format!("{} printed {value}, which is not a number", number.name)));
    }
    named.iter().zip(numbers).find_map(|(number, printed)| past_limit(number, printed)).map(|r| (Verdict::Failed, r))
}

/// The value and unit `line` prints for `name`, when it is a `name=value unit` line for that name.
fn printed_as<'a>(line: &'a str, name: &str) -> Option<(&'a str, &'a str)> {
    let (printed, rest) = line.trim().split_once('=')?;
    if printed != name || printed.is_empty() || printed.contains(char::is_whitespace) {
        return None;
    }
    Some(rest.split_once(char::is_whitespace).map_or((rest, ""), |(value, unit)| (value, unit.trim())))
}

/// `text` read as a finite number; `None` for anything else, `inf` and `NaN` included.
fn finite(text: &str) -> Option<f64> {
    text.parse::<f64>().ok().filter(|value| value.is_finite())
}

/// Why `printed` is past `number`'s limit, when it is below its `min` or above its `max`.
fn past_limit(number: &MeasureNumber, printed: &PrintedNumber) -> Option<String> {
    let shown = format!("{} {}", printed.value, printed.unit);
    let shown = shown.trim_end();
    if let Some(min) = number.min.filter(|min| printed.value < *min) {
        return Some(format!("{} is {shown}, below its min {min}", number.name));
    }
    number.max.filter(|max| printed.value > *max).map(|max| format!("{} is {shown}, above its max {max}", number.name))
}
