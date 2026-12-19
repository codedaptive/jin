use std::collections::{BTreeMap, BTreeSet};

pub fn tracer_faults_note(faults: impl IntoIterator<Item = (String, Vec<String>)>) -> Option<String> {
    let mut grouped = BTreeMap::<String, BTreeSet<String>>::new();
    for (entry, ids) in faults {
        grouped.entry(entry).or_default().extend(ids);
    }
    if grouped.is_empty() {
        return None;
    }
    let entries: Vec<_> = grouped.into_iter().map(|(entry, ids)| {
        format!("{entry} ({})", ids.into_iter().collect::<Vec<_>>().join(", "))
    }).collect();
    Some(format!(
        "The tracer could not see these programs through a fault of its own; the results of the tests that started them stand without their reads: {}.",
        entries.join("; ").replace(['\r', '\n'], " ")
    ))
}

#[cfg(test)]
#[path = "tracer_faults_note_tests.rs"]
mod tests;
