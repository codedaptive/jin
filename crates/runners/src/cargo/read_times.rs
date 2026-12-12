use std::collections::HashMap;

use super::binary_header::binary_header;
use super::libtest_summary::libtest_summary;
use crate::text::RunLog;
use crate::TestTime;

pub(crate) fn read_times(log: &RunLog<'_>) -> Vec<TestTime> {
    let mut times: Vec<TestTime> = Vec::new();
    let mut seen: HashMap<(String, String), usize> = HashMap::new();
    let mut target: Option<String> = None;
    for line in log.plain_lines() {
        if let Some(header) = binary_header(&line) {
            target = target_name(&line, header);
            continue;
        }
        if libtest_summary(&line).is_some() {
            if let Some((name, seconds)) = target.take().zip(summary_seconds(&line)) {
                times.push(TestTime { name, seconds });
            }
            continue;
        }
        let Some((key, seconds)) = nextest_time(&line) else { continue };
        match seen.get(&key) {
            Some(&index) => times[index].seconds = seconds,
            None => {
                times.push(TestTime { name: key.1.clone(), seconds });
                seen.insert(key, times.len() - 1);
            }
        }
    }
    times
}

fn target_name(line: &str, header: String) -> Option<String> {
    let line = line.trim();
    if line.starts_with("Running ") {
        return header.split_once(' ').map(|(_, source)| source.to_string());
    }
    line.starts_with("Doc-tests ").then_some(header)
}

fn summary_seconds(line: &str) -> Option<f64> {
    line.split_once("finished in ")?.1.trim().strip_suffix('s')?.parse().ok()
}

fn nextest_time(line: &str) -> Option<((String, String), f64)> {
    let (head, rest) = line.trim().split_once('[')?;
    let (time, after) = rest.split_once(']')?;
    let timed = match head.split_whitespace().collect::<Vec<_>>().as_slice() {
        ["FLAKY", _] => true,
        ["TRY", attempt, status] => attempt.parse::<u32>().is_ok() && finished(status),
        [status] => finished(status),
        _ => false,
    };
    timed.then_some(())?;
    let seconds = time.trim().strip_suffix('s')?.parse().ok()?;
    let mut words = after.split_whitespace().rev();
    let name = words.next()?.to_string();
    Some(((words.next().unwrap_or("").to_string(), name), seconds))
}

fn finished(status: &str) -> bool {
    matches!(status, "PASS" | "FAIL" | "LEAK" | "LEAK-FAIL" | "TIMEOUT" | "ABORT") || status.starts_with("SIG")
}
