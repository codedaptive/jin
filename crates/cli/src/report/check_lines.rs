//! check_lines: one check's lines in the plain answer.
use super::check_detail::check_detail;
use super::{verdict_word, CheckReport, Verdict};
use receipts::{verdict_label, Number, Verdict as R};

/// The check's lines, without line ends: the first line (id padded to `id_width`, kind, verdict word, detail, two
/// spaces between, `  (local)` last when local; for "checks", where nothing ran, the verdict word only when it is
/// `not available`), then each failure's place and name with its message below, then each flaky test as
/// `  flaky  place  name` with its message below when it has one, then
/// `  gone since the last run: ` and the gone tests' names when there are any, then `  numbers: ` and the shown
/// receipt's numbers as `name=value unit` (`name=value` when the unit is empty), comma-separated, when there are any,
/// then each other named platform's newest receipt as `  other    <platform>  <verdict>  receipt <id>` (the words of
/// `ccjin show`'s `other` line), then the receipt file this run wrote, then `  earlier results moved to: ` and where
/// this run moved an earlier results file, when it moved one (spec s10), then `  note: ` and each note, one line each.
pub fn check_lines(c: &CheckReport, verb: &str, id_width: usize) -> Vec<String> {
    let mut first = format!("{:<id_width$}  {}", c.id, c.kind);
    if verb != "checks" || c.verdict == Verdict::Receipt(R::NotAvailable) {
        first = format!("{first}  {}", verdict_word(c.verdict));
    }
    let detail = check_detail(c, verb);
    if !detail.is_empty() {
        first = format!("{first}  {detail}");
    }
    if c.local {
        first.push_str("  (local)");
    }
    let mut lines = vec![first];
    for f in &c.failures {
        lines.push(format!("  {}  {}", f.place, f.name));
        lines.push(format!("    {}", f.message));
    }
    for f in &c.flaky {
        lines.push(format!("  flaky  {}  {}", f.place, f.name));
        if !f.message.is_empty() {
            lines.push(format!("    {}", f.message));
        }
    }
    if !c.gone.is_empty() {
        lines.push(format!("  gone since the last run: {}", c.gone.join(", ")));
    }
    if !c.numbers.is_empty() {
        lines.push(format!("  numbers: {}", c.numbers.iter().map(number_text).collect::<Vec<_>>().join(", ")));
    }
    for o in &c.others {
        lines.push(format!("  other    {}  {}  receipt {}", o.platform, verdict_label(o.verdict), o.receipt));
    }
    if let Some(file) = &c.receipt_file {
        lines.push(format!("  receipt: {file}"));
    }
    if let Some(moved) = &c.moved_results {
        lines.push(format!("  earlier results moved to: {moved}"));
    }
    lines.extend(c.notes.iter().map(|note| format!("  note: {note}")));
    lines
}

fn number_text(n: &Number) -> String {
    match n.unit.as_str() {
        "" => format!("{}={}", n.name, n.value),
        unit => format!("{}={} {unit}", n.name, n.value),
    }
}
