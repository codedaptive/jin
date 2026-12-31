use crate::{known_outcome, Observation, RecordTime, UNKNOWN_OUTCOME, UNREADABLE_FORGOTTEN, UNREADABLE_TIME};

pub fn read_record(
    forgotten: Option<i64>,
    id: Option<&str>,
    time: Option<i64>,
    outcome: Option<&str>,
    build: impl FnOnce() -> Result<Option<String>, String>,
    reason: impl FnOnce() -> Result<Option<cjin_rows::Reason>, String>,
    duration: impl FnOnce() -> Result<Option<i64>, String>,
    output: impl FnOnce() -> Result<(), String>,
) -> Result<Observation, String> {
    if forgotten != Some(0) {
        return Err(UNREADABLE_FORGOTTEN.into());
    }
    let id = id.ok_or("unreadable id")?;
    let time = time.ok_or(UNREADABLE_TIME)?;
    let outcome = outcome.ok_or("unreadable outcome")?;
    if !known_outcome(outcome) {
        return Err(UNKNOWN_OUTCOME.into());
    }
    let cjin = build()?;
    let reason = reason()?;
    let duration_ms = duration()?;
    output()?;
    Ok(Observation { time: RecordTime::At(time), id: id.into(), outcome: outcome.into(), cjin, reason, duration_ms })
}

#[cfg(test)]
#[path = "read_record_tests.rs"]
mod tests;
