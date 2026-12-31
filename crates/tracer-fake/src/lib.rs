//! Scripted process reports and the calls that consumed them.
mod settle;
pub use settle::settle;

use cjin_tracer::{Traced, Tracer};
use std::collections::VecDeque;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

/// The complete request made to the tracer.
#[derive(Debug, PartialEq, Eq)]
pub struct Call {
    pub program: OsString,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub keep: Vec<String>,
    pub env: Vec<(String, String)>,
    pub limit: Duration,
    pub tools: Option<PathBuf>,
}
/// Each invocation consumes one report.
pub struct Fake {
    replies: Mutex<VecDeque<Traced>>,
    pub calls: Mutex<Vec<Call>>,
}

impl Fake {
    /// Returns the supplied replies in order.
    pub fn new(replies: impl IntoIterator<Item = Traced>) -> Self {
        Self { replies: Mutex::new(replies.into_iter().collect()), calls: Mutex::default() }
    }
}

impl Tracer for Fake {
    fn trace(
        &self,
        program: &OsStr,
        args: &[String],
        cwd: &Path,
        keep: &[String],
        env: &[(String, String)],
        limit: Duration,
        tools: Option<&Path>,
    ) -> Traced {
        self.calls.lock().unwrap().push(Call {
            program: program.to_owned(),
            args: args.to_vec(),
            cwd: cwd.into(),
            keep: keep.to_vec(),
            env: env.to_vec(),
            limit,
            tools: tools.map(Path::to_owned),
        });
        self.replies.lock().unwrap().pop_front().expect("unexpected command")
    }
}
