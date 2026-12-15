//! Run one selected file with one complete scan stream.
use super::*;
use cjin_rows::PythonEnvironment;
use std::{collections::BTreeSet, path::{Path, PathBuf}};

/// Never fold a repository path or a symlink into the repository into a machine declaration.
pub(super) fn retain_inputs(env: &PythonEnvironment, reads: &mut BTreeSet<PathBuf>, top: &Path) {
    reads.retain(|path| {
        if path.starts_with(top) { return true; }
        let real = path.canonicalize().unwrap_or_else(|_| path.clone());
        if real.starts_with(top) { return true; }
        if env.roots.iter().any(|root| real.starts_with(root)) { return false; }
        // The fingerprint also follows individual file links in an installed directory.
        let Some(parent) = path.parent().filter(|_| path.is_symlink()) else { return true };
        !parent.canonicalize().is_ok_and(|dir| env.roots.iter().any(|root| dir.starts_with(root)))
    });
}

impl Pytest<'_> {
    pub(super) fn trace(&self, runner: &RunnerConfig, cases: &[&TestCase], nodes: Vec<String>) -> Result<Vec<TestRun>, RunError> {
        let ctx = &self.0;
        let case = cases[0];
        let started = begin(ctx);
        let mut rows = Vec::new();
        let python = runner.program.clone().unwrap_or_else(|| "python3".into());
        let environment = ctx.evaluator.python_environment(&runner.name, &python, &ctx.config.caller_env)?;
        rows.push(environment.row.clone());
        std::fs::create_dir_all(ctx.state).map_err(|e| format!("4:cannot prepare pytest trace: {e}"))?;
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let pid = std::process::id();
        let scans = ctx.state.join(format!("scans-{pid}-{n}"));
        if scans.exists() {
            std::fs::remove_file(&scans).map_err(|e| format!("4:cannot clear old pytest trace: {e}"))?;
        }
        let parent = format!("scan_parent = {pid}");
        let script = [
            include_str!("environment.py"), include_str!("imports.py"), SCAN_WRITER,
            include_str!("reports.py"), &parent, include_str!("inputs.py"),
        ].join("\n");
        let mut args = vec![
            "-c".into(),
            script,
            scans.to_string_lossy().into_owned(),
            "-p".into(),
            "no:cacheprovider".into(),
            "--rootdir=.".into(),
            "-q".into(),
        ];
        args.extend(nodes);
        let mut reports = results::Reports::new();
        let mut code = None;

        let mut imports = Vec::new();
        let mut result = execute(
            ctx,
            case,
            started,
            Command { program: python, args, cwd: ctx.evaluator.top().to_owned(), env: python_env(ctx), rows, graph: None },
            |trace| {
                code = trace.code;
                retain_inputs(&environment, trace.reads, ctx.evaluator.top());
                imports = scans::read(&scans, trace, &mut reports)?;
                Ok(())
            },
        )?;
        result.imports = scans::registered(&result.rows, imports, ctx.evaluator.top(), &ctx.config.outside);
        results::split(cases, reports, code, result)
    }
}
