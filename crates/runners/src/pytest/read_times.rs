use std::collections::HashMap;

use crate::text::RunLog;
use crate::TestTime;

pub(crate) fn read_times(log: &RunLog<'_>) -> Vec<TestTime> {
    let mut times: Vec<TestTime> = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut in_durations = false;
    for line in log.plain_lines() {
        let line = line.trim();
        if line.starts_with('=') && line.ends_with('=') {
            in_durations = durations_header(line.trim_matches('='));
            continue;
        }
        if !in_durations {
            continue;
        }
        let Some((name, seconds)) = phase_time(line) else { continue };
        match seen.get(name) {
            Some(&index) => times[index].seconds += seconds,
            None => {
                seen.insert(name.to_string(), times.len());
                times.push(TestTime { name: name.to_string(), seconds });
            }
        }
    }
    times
}

fn durations_header(title: &str) -> bool {
    match title.split_whitespace().collect::<Vec<_>>().as_slice() {
        ["slowest", "durations"] | ["slowest", "test", "durations"] => true,
        ["slowest", n, "durations"] | ["slowest", n, "test", "durations"] => n.parse::<usize>().is_ok(),
        _ => false,
    }
}

fn phase_time(line: &str) -> Option<(&str, f64)> {
    let (time, rest) = line.split_once(char::is_whitespace)?;
    let (phase, name) = rest.trim_start().split_once(char::is_whitespace)?;
    if !matches!(phase, "setup" | "call" | "teardown") {
        return None;
    }
    let seconds = time.strip_suffix('s')?.parse::<f64>().ok()?;
    (seconds.is_finite() && seconds >= 0.0).then_some((name.trim(), seconds))
}
