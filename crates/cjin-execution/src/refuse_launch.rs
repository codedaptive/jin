use super::Refused;
use cjin_rows::Row;
use cjin_runner::RunError;
use std::time::Duration;

pub(super) fn refuse_launch(id: &str, cases: usize, rows: &[Row]) -> Result<(), Box<Refused>> {
    let Some(stop) = cjin_runner::launch_refused() else { return Ok(()) };
    let error = RunError::Bounded {
        stop, message: super::stop_message(id, Duration::ZERO, stop), kept: vec![None; cases.max(1)], fault: None,
    };
    Err(Box::new(Refused { error, inputs: rows.to_vec() }))
}
