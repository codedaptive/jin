use cjin_rows::Row;
use std::ffi::OsString;
use std::path::PathBuf;

pub struct Command {
    pub program: OsString,
    pub tool_run: bool,
    pub cases: usize,
    pub ids: Vec<String>,
    pub file: String,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub env: Vec<(String, String)>,
    pub rows: Vec<Row>,
    pub graph: Option<(String, Vec<Row>)>,
    pub quiet: Option<std::time::Duration>,
    pub grace: std::time::Duration,
    pub untracked: Vec<String>,
    pub rewrites: Option<crate::Rewrites>,
}
