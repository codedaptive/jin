use super::check_detail::check_detail;
use super::{number_text, verdict_word, CheckReport, Verdict};
use receipts::{verdict_label, Verdict as R};

pub fn check_lines(c: &CheckReport, verb: &str, id_width: usize) -> Vec<String> {
    let mut lines = vec![first_line(c, verb, id_width)];
    for f in &c.failures {
        lines.push(format!("  {}  {}", f.place, f.name));
        lines.push(format!("    {}", f.message));
    }
    if let Some(tail) = c.log_tail.as_ref().filter(|t| !t.is_empty()) {
        lines.push(format!("  last {} lines of its output:", tail.len()));
        lines.extend(tail.iter().map(|line| format!("    {line}")));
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
    append_locations(c, &mut lines);
    lines.extend(c.notes.iter().map(|note| format!("  note: {note}")));
    lines
}

fn first_line(c: &CheckReport, verb: &str, id_width: usize) -> String {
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
    if c.local_proof {
        first.push_str("  local proof");
    }
    first
}

fn append_locations(c: &CheckReport, lines: &mut Vec<String>) {
    if let Some(file) = &c.receipt_file {
        lines.push(format!("  receipt: {file}"));
    }
    if let Some(text) = &c.whole_output {
        lines.push(format!("  whole output: {text}"));
    }
    if let Some(moved) = &c.moved_results {
        lines.push(format!("  earlier results moved to: {moved}"));
    }
}
