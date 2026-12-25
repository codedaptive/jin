use crate::CallStart;

pub fn call_order(start: &CallStart, id: i64) -> (i64, u32, i64) {
    (start.started_ms, start.pid, id)
}
