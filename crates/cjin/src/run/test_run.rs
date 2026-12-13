//! What running one test gave.

use crate::rows::Row;

/// A test's outcome (`pass`, `fail`, `error`), why when it is an error, its output, its duration, and its
/// registration rows (built from its build record, its trace and the build-level rows). `refused` is set when
/// the run must not be recorded (the tracer could not see a program, or the test read an untracked file).
pub struct TestRun {
    pub outcome: String,
    pub why: String,
    pub output: String,
    pub duration_ms: i64,
    pub rows: Vec<Row>,
    pub refused: Option<String>,
    /// The package's compilation graph, registered through the one group row in `rows`: (name, hash, members).
    pub group: Option<(String, String, Vec<Row>)>,
}
