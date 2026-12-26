use crate::known_outcome::known_outcome;
use crate::{Observation, RecordTime, UNREADABLE_FORGOTTEN, UNREADABLE_TIME};

pub fn read_record(
    forgotten: Option<i64>,
    id: Option<&str>,
    time: Option<i64>,
    outcome: Option<&str>,
    build: impl FnOnce() -> Result<Option<String>, String>,
    reason: impl FnOnce() -> Result<Option<cjin_rows::Reason>, String>,
    output: impl FnOnce() -> Result<(), String>,
) -> Result<Observation, String> {
    if forgotten != Some(0) {
        return Err(UNREADABLE_FORGOTTEN.into());
    }
    let id = id.ok_or("unreadable id")?;
    let time = time.ok_or(UNREADABLE_TIME)?;
    let outcome = outcome.ok_or("unreadable outcome")?;
    if !known_outcome(outcome) {
        return Err("unknown outcome".into());
    }
    let cjin = build()?;
    let reason = reason()?;
    output()?;
    Ok(Observation { time: RecordTime::At(time), id: id.into(), outcome: outcome.into(), cjin, reason })
}

#[cfg(test)]
#[path = "read_record_tests.rs"]
mod tests;
