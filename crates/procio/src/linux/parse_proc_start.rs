use crate::LiveProcess;
use std::time::{Duration, SystemTime};

const TICK_MS: u64 = 10;

pub(crate) fn parse_proc_start(text: &str, boot: SystemTime) -> Option<LiveProcess> {
    let (pid, rest) = text.split_once(" (")?;
    pid.parse::<u32>().ok()?;
    let (_, fields) = rest.rsplit_once(')')?;
    let mut fields = fields.split_whitespace();
    if matches!(fields.next()?.parse::<char>().ok()?, 'Z' | 'X') {
        return None;
    }
    let parent = fields.next()?.parse().ok()?;
    let ticks = fields.nth(17)?.parse::<u64>().ok()?;
    Some(LiveProcess {
        born: boot.checked_add(Duration::from_millis(ticks.checked_mul(TICK_MS)?))?,
        parent,
    })
}
