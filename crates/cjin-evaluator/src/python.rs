//! Compute a Python environment once for all workers, and again at the final proof check.
use super::Evaluator;
use cjin_rows::{PythonEnvironment, Row, DECL};
use std::collections::HashMap;
use std::process::Command;

#[derive(Default)]
pub(super) struct Python {
    programs: HashMap<String, String>,
    keep: Vec<String>,
    cached: std::sync::Mutex<HashMap<String, Result<PythonEnvironment, String>>>,
}

impl Evaluator {
    /// Bind names from the current configuration. Stored rows never choose an executable.
    pub fn with_python(mut self, programs: impl Iterator<Item = (String, String)>, keep: &[String]) -> Self {
        self.python.programs.extend(programs);
        self.python.keep = keep.to_vec();
        self
    }

    /// Make the final verification independent of the environment before the traces.
    pub fn refresh_python(&self) {
        self.python.cached.lock().unwrap().clear();
    }

    pub(super) fn python_hash(&self, runner: &str) -> String {
        let Some(program) = self.python.programs.get(runner) else { return "?".into() };
        self.inspect(runner, program, &self.python.keep).map_or_else(|_| "?".into(), |env| env.row.hash)
    }

    pub(super) fn inspect(&self, runner: &str, program: &str, keep: &[String]) -> Result<PythonEnvironment, String> {
        let mut cache = self.python.cached.lock().unwrap();
        cache.entry(runner.to_owned()).or_insert_with(|| {
            let mut command = Command::new(program);
            command.current_dir(&self.top).env_clear().env("PYTHONDONTWRITEBYTECODE", "1");
            for name in cjin_rows::session::common(keep).chain(["PATH", "SYSTEMROOT"]) {
                if let Some(value) = std::env::var_os(name) { command.env(name, value); }
            }
            let output = command.args(["-c", include_str!("fingerprint.py")]).output()
                .map_err(|e| format!("4:cannot inspect Python runner {runner}: {e}"))?;
            let parsed = serde_json::from_slice::<(String, Vec<std::path::PathBuf>)>(&output.stdout);
            let (digest, roots) = parsed.ok().filter(|(hash, _)| output.status.success() && hash.len() == 64)
                .ok_or_else(|| format!("4:cannot fingerprint Python runner {runner}: {}", String::from_utf8_lossy(&output.stderr)))?;
            let row = Row::new(DECL, format!("python:{runner}"), cjin_rows::program_hash(format!("{program}\0{digest}").as_bytes()));
            Ok(PythonEnvironment { row, roots })
        }).clone()
    }
}
