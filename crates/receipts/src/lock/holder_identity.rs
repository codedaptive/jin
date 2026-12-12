use std::path::Path;

use crate::process::process_started;

pub(crate) fn holder_identity(path: &Path) -> Option<(u32, u64)> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut fields = text.split_whitespace();
    let pid = fields.next()?.parse().ok()?;
    let taken = fields.next()?.parse().ok()?;
    let started = fields.next()?;
    if fields.next().is_some() {
        return None;
    }
    if started != "-" {
        let recorded = started.parse::<u64>().ok()?;
        if process_started(pid).is_some_and(|actual| actual != recorded) {
            return None;
        }
    }
    Some((pid, taken))
}
