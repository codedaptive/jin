//! answer_from_report: a report's answer, its exit code and next step, in plain text or JSON.
use super::Answer;
use crate::exit::{exit_status_for, next_step};
use crate::report::{render_json, render_plain, Report};

/// The answer for `r`: the exit code it earns and the next step for that code, rendered as plain text or (with
/// `json`) one JSON object without `saved`.
pub fn answer_from_report(r: &Report, json: bool) -> Answer {
    let status = exit_status_for(r);
    let next = next_step(r, status);
    let code = status as u8;
    let stdout = if json { render_json(r, code, &next, None) } else { render_plain(r, &next) };
    Answer { stdout, code, ..Answer::default() }
}
