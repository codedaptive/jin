use cjin_store::now_ms;

pub(crate) fn next_time(last: Option<i64>) -> i64 {
    let now = now_ms();
    last.map_or(now, |time| now.max(time.saturating_add(1)))
}

#[cfg(test)]
#[path = "next_time_tests.rs"]
mod tests;
