use std::time::Duration;

use crate::machine_cpu::MachineCpu;

const TICK: Duration = Duration::from_millis(10);
const IDLE: usize = 3;
const IOWAIT: usize = 4;
const BEFORE_GUEST: usize = 8;

pub(crate) fn parse_stat_cpu(text: &str) -> Option<MachineCpu> {
    let mut busy = None;
    let mut processors = 0u32;
    for line in text.lines() {
        let mut words = line.split_whitespace();
        match words.next() {
            Some("cpu") => busy = Some(busy_ticks(words)?),
            Some(word) if is_one_processor(word) => processors = processors.checked_add(1)?,
            _ => {}
        }
    }
    if processors == 0 {
        return None;
    }
    Some(MachineCpu { counters: vec![busy?], wraps_at: None, tick: TICK, processors })
}

fn busy_ticks<'a>(fields: impl Iterator<Item = &'a str>) -> Option<u64> {
    let values = fields.take(BEFORE_GUEST).map(str::parse::<u64>).collect::<Result<Vec<u64>, _>>().ok()?;
    if values.len() <= IDLE {
        return None;
    }
    values
        .iter()
        .enumerate()
        .filter(|&(field, _)| field != IDLE && field != IOWAIT)
        .try_fold(0u64, |sum, (_, &value)| sum.checked_add(value))
}

fn is_one_processor(word: &str) -> bool {
    word.strip_prefix("cpu").is_some_and(|number| !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()))
}
