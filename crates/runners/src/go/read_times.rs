use super::parse_event::parse_event;
use super::result_line::result_line;
use super::transcript::transcript;
use crate::text::RunLog;
use crate::TestTime;

pub(crate) fn read_times(log: &RunLog<'_>) -> Vec<TestTime> {
    if log.lines().any(|line| parse_event(&line).is_some()) {
        return Vec::new();
    }
    transcript(log)
        .filter_map(|line| {
            let (name, _, bracket) = result_line(&line)?;
            let seconds = bracket.strip_suffix('s')?.parse().ok()?;
            Some(TestTime { name: name.to_string(), seconds })
        })
        .collect()
}
