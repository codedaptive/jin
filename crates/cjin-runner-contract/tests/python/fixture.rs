use cjin_cases::{JinConfig, RunnerConfig};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_tracer_procio::Procio;
use std::path::PathBuf;

pub(crate) const PYTHON: &str = if cfg!(target_os = "macos") { "/opt/homebrew/bin/python3" } else { "python3" };

pub(crate) fn config(kind: &str) -> JinConfig {
    let program = (kind == "pytest").then(|| PYTHON.to_owned());
    let runner = RunnerConfig { name: "r".into(), kind: kind.into(), roots: vec!["sample".into()], program };
    JinConfig { runners: vec![runner], ..Default::default() }
}

#[cfg(windows)]
fn plain(path: PathBuf) -> PathBuf {
    match path.to_str().and_then(|text| text.strip_prefix(r"\\?\")) {
        Some(rest) if matches!(rest.as_bytes(), [letter, b':', ..] if letter.is_ascii_alphabetic()) => PathBuf::from(rest),
        _ => path,
    }
}

#[cfg(not(windows))]
fn plain(path: PathBuf) -> PathBuf {
    path
}

pub(crate) fn fixture(kind: &str, tracked: &[&str], check: impl FnOnce(Execution)) {
    static PYTEST: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _cold_start = (kind == "pytest").then(|| PYTEST.lock().unwrap_or_else(|e| e.into_inner()));
    let tmp = tempfile::tempdir().unwrap();
    let real = tmp.path().canonicalize().unwrap();
    let top = plain(real.clone());
    std::fs::create_dir(top.join("sample")).unwrap();
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(real.join("state")).set_up().unwrap();
    check(Execution {
        config: &config(kind),
        tracked: &tracked.iter().map(|path| path.to_string()).collect(),
        evaluator: &evaluator,
        state: &state,
        tracer: &Procio,
        tools: None,
        events: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    });
}
