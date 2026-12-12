use runners::text::RunLog;
use std::collections::VecDeque;

pub fn log_tail(log: &[u8]) -> Vec<String> {
    let mut tail = VecDeque::with_capacity(20);
    for line in RunLog::text(&String::from_utf8_lossy(log)).plain_lines() {
        if line.trim().is_empty() {
            continue;
        }
        if tail.len() == 20 {
            tail.pop_front();
        }
        tail.push_back(match line.char_indices().nth(400) {
            Some((cut, _)) => format!("{}...", &line[..cut]),
            None => line,
        });
    }
    tail.into()
}
