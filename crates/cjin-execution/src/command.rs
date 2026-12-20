use cjin_rows::Row;
use std::path::PathBuf;

pub struct Command {
    pub program: String,
    pub tests: Vec<String>,
    pub cases: usize,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub env: Vec<(String, String)>,
    pub rows: Vec<Row>,
    pub graph: Option<(String, Vec<Row>)>,
    pub quiet: Option<std::time::Duration>,
    pub grace: std::time::Duration,
    pub untracked: Vec<String>,
}
