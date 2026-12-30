use super::Refused;
use cjin_rows::Row;
use cjin_runner::{Ending, RunError};

pub(super) fn refuse_launch(id: &str, rows: &[Row]) -> Result<(), Box<Refused>> {
    let Some(stop) = cjin_runner::launch_refused() else { return Ok(()) };
    let error = RunError::from(Ending::NeverStarted { stop, message: cjin_runner::stop_text(stop, id) });
    Err(Box::new(Refused { error, inputs: rows.to_vec(), launched: None }))
}
