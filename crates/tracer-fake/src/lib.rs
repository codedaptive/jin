//! Scripted process reports in invocation order.
use cjin_tracer::{Traced, Tracer};
use std::collections::VecDeque;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;
/// Each invocation consumes one report.
pub struct Fake(pub Mutex<VecDeque<Traced>>);
impl Tracer for Fake {
    fn trace(
        &self,
        _program: &str,
        _args: &[String],
        _cwd: &Path,
        _keep: &[String],
        _env: &[(String, String)],
        _limit: Duration,
        _tools: Option<&Path>,
    ) -> Traced {
        self.0.lock().unwrap().pop_front().expect("unexpected command")
    }
}
