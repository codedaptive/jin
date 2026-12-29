use crate::missing_record_line::missing_record_line;
use cjin_store::{Unread, UnreadKind};

pub(crate) fn missing_receipt_lines(id: &str, word: &str, code: &str, unread: &[Unread]) -> Vec<String> {
    let name = format!("{id} {word} {code}");
    unread.iter()
        .filter(|record| record.kind == UnreadKind::Receipt && record.name == name)
        .map(|record| missing_record_line(id, &record.reason))
        .collect()
}

#[cfg(test)]
#[path = "missing_receipt_lines_tests.rs"]
mod tests;
