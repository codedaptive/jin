use std::collections::HashMap;

use super::binary_header::binary_header;
use super::failure_details::failure_details;
use super::libtest_section::LibtestSection;
use super::libtest_summary::libtest_summary;
use super::nextest_line::nextest_line;
use crate::text::RunLog;
use crate::{TestEntry, TestOutcome};

struct Reading {
    entry: TestEntry,
    first: (usize, usize),
    nextest: bool,
}

type Entries = HashMap<(String, String), Reading>;

pub fn read_tests(log: &RunLog<'_>) -> Vec<TestEntry> {
    let mut entries = Entries::new();
    let mut binary = String::new();
    let mut section = LibtestSection::default();
    let mut in_try = false;
    let summary_failed = summary_failed(log);
    for (at, line) in log.plain_lines().enumerate() {
        if let Some(header) = binary_header(&line) {
            if !in_try {
                settle(&mut entries, &binary, section, &summary_failed);
            }
            section = LibtestSection::default();
            binary = header;
            in_try = try_block(&line);
            continue;
        }
        let result = if in_try { None } else { section.read(&line, at) };
        match result {
            Some((_, TestOutcome::Failed, _)) if summary_failed.get(&binary) == Some(&0) => continue,
            Some((name, outcome, seen)) => {
                let reading = reading(&mut entries, binary.clone(), name, outcome, seen);
                record(&mut reading.entry, outcome, false);
            }
            None => {
                if let Some((id, name, outcome, flaky)) = nextest_line(&line) {
                    let reading = reading(&mut entries, id, name, outcome, (at, 0));
                    record(&mut reading.entry, outcome, flaky);
                    reading.nextest = true;
                }
            }
        }
    }
    if !in_try {
        settle(&mut entries, &binary, section, &summary_failed);
    }
    let mut ordered: Vec<_> = entries.into_iter().collect();
    ordered.sort_by_key(|(_, reading)| reading.first);
    add_failure_details(&mut ordered, log);
    ordered.into_iter().map(|(_, reading)| reading.entry).collect()
}

fn reading(
    entries: &mut Entries,
    binary: String,
    name: String,
    outcome: TestOutcome,
    seen: (usize, usize),
) -> &mut Reading {
    let reading = entries.entry((binary, name)).or_insert_with_key(|key| Reading {
        entry: TestEntry::new(&key.1, outcome),
        first: seen,
        nextest: false,
    });
    reading.first = reading.first.min(seen);
    reading
}

fn settle(entries: &mut Entries, binary: &str, mut section: LibtestSection, summary_failed: &HashMap<String, u64>) {
    for (name, outcome, message, seen) in section.settle(summary_failed.get(binary).copied()) {
        let reading = reading(entries, binary.to_owned(), name, outcome, seen);
        if reading.nextest {
            continue;
        }
        record(&mut reading.entry, outcome, false);
        reading.entry.message = message.filter(|_| outcome == TestOutcome::Failed).map(str::to_owned);
    }
}

fn record(entry: &mut TestEntry, outcome: TestOutcome, flaky: bool) {
    entry.flaky = outcome == TestOutcome::Passed && (flaky || entry.flaky || entry.outcome == TestOutcome::Failed);
    entry.outcome = outcome;
}

fn try_block(header: &str) -> bool {
    header.trim_start().starts_with("--- TRY ")
}

fn summary_failed(log: &RunLog<'_>) -> HashMap<String, u64> {
    let mut section = String::new();
    let mut in_try = false;
    let mut failed: HashMap<String, u64> = HashMap::new();
    for line in log.plain_lines() {
        if let Some(header) = binary_header(&line) {
            section = header;
            in_try = try_block(&line);
        } else if let Some((_, count)) = libtest_summary(&line).filter(|_| !in_try) {
            *failed.entry(section.clone()).or_default() += count;
        }
    }
    failed
}

fn add_failure_details(entries: &mut [((String, String), Reading)], log: &RunLog<'_>) {
    let details = failure_details(log);
    for ((binary, name), reading) in entries {
        let entry = &mut reading.entry;
        if entry.message.is_some() || !(entry.outcome == TestOutcome::Failed || entry.flaky) {
            continue;
        }
        if let Some((_, _, place, message)) = details.iter().find(|(b, n, _, _)| b == binary && n == name) {
            entry.place = Some(place.clone());
            entry.message = Some(message.clone());
        }
    }
}
