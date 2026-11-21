//! `MeasureRun`: what one run of a plain measure gives (spec s15).

use super::PrintedNumber;
use crate::CheckRun;

/// One run of a plain measure: the run as for any check, its outcome read from the numbers it printed, and those
/// numbers.
#[derive(Debug, Clone, PartialEq)]
pub struct MeasureRun {
    /// The run, its outcome the measure's verdict.
    pub run: CheckRun,
    /// The named numbers the run printed with a value that is a number, in the order the check names them; empty
    /// when the check is not a measure, the run did not exit or its log could not be read.
    pub numbers: Vec<PrintedNumber>,
}
