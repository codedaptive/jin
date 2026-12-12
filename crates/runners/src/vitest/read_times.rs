use std::collections::HashMap;

use super::verbose_entry::verbose_entry;
use crate::text::RunLog;
use crate::{TestOutcome, TestTime};

pub(crate) fn read_times(log: &RunLog<'_>) -> Vec<TestTime> {
    let mut times: Vec<TestTime> = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    for line in log.plain_lines() {
        let Some(entry) = verbose_entry(&line).filter(|entry| entry.outcome != TestOutcome::Skipped) else { continue };
        let Some(seconds) = duration(&line) else { continue };
        match seen.get(&entry.name) {
            Some(&at) => times[at].seconds = seconds,
            None => {
                seen.insert(entry.name.clone(), times.len());
                times.push(TestTime { name: entry.name, seconds });
            }
        }
    }
    times
}

fn duration(line: &str) -> Option<f64> {
    let line = line.trim_end();
    let line = without(line, " ", " MB heap used").map_or(line, |(head, _)| head);
    let line = without(line, " (repeat x", ")").map_or(line, |(head, _)| head);
    let line = without(line, " (retry x", ")").map_or(line, |(head, _)| head);
    let (_, millis) = without(line, " ", "ms")?;
    Some(millis.parse::<f64>().ok()? / 1000.0)
}

fn without<'a>(text: &'a str, before: &str, after: &str) -> Option<(&'a str, &'a str)> {
    text.strip_suffix(after)?
        .rsplit_once(before)
        .filter(|(_, digits)| !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()))
}
