use std::path::PathBuf;

use crate::{TestEntry, TestTime};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CheckRun {
    pub outcome: receipts::Outcome,
    pub entries: Vec<TestEntry>,
    pub tests_not_counted: bool,
    pub report: Option<procio::RunReport>,
    pub other_load: Option<f64>,
    pub test_times: Vec<TestTime>,
    pub code_before: Option<String>,
    pub code_after: Option<String>,
    pub missing: Vec<String>,
    pub results_file: Option<PathBuf>,
    pub moved_results: Option<PathBuf>,
}
