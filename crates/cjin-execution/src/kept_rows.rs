use crate::{changes::LOST, Refused};
use cjin_rows::{Row, UNCHECKED};

impl Refused {
    pub fn kept_rows(&self) -> Vec<Row> {
        let mut rows = self.inputs.clone();
        if self.changed.is_empty() { return rows; }
        let changed: std::collections::BTreeSet<_> = self.changed.iter().map(String::as_str).collect();
        let mut matched = std::collections::BTreeSet::new();
        for row in &mut rows {
            if changed.contains(row.name.as_str()) {
                matched.insert(row.name.as_str());
                row.hash = UNCHECKED.into();
            }
        }
        if changed.contains(LOST) || matched.len() != changed.len() {
            if rows.is_empty() {
                return self.changed.iter().map(|name| Row::new(cjin_rows::WT, name, UNCHECKED)).collect();
            }
            for row in &mut rows { row.hash = UNCHECKED.into(); }
        }
        rows
    }
}

#[cfg(test)]
#[path = "kept_rows_tests.rs"]
mod tests;
