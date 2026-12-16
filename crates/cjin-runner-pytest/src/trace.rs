//! Run one selected file with one complete scan stream.
use super::*;

impl Pytest<'_> {
    pub(super) fn trace(&self, runner: &RunnerConfig, cases: &[&TestCase], nodes: Vec<String>) -> Result<Vec<TestRun>, RunError> {
        let ctx = &self.0;
        let case = cases[0];
        let started = begin(ctx);
        let python = runner.program.clone().unwrap_or_else(|| "python3".into());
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
            &bootstrap(ctx), SCAN_WRITER,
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
        let failed = std::path::PathBuf::from(format!("{}.failed", scans.display()));
        let _ = std::fs::remove_file(&failed);
        let mut reports = results::Reports::new();
        let mut code = None;
        let result = execute(
            ctx,
            case,
            started,
            Command { program: python, cases: cases.len(), args, cwd: ctx.evaluator.top().to_owned(), env: python_env(ctx), rows: Vec::new(), graph: None },
            |trace| {
                code = trace.code;
                scans::read(&scans, trace, &mut reports, ctx)
            },
        );
        let early = results::read_failed(&failed);
        let _ = std::fs::remove_file(&failed);
        match result {
            Ok(run) => {
                for (node, report) in early {
                    reports.entry(node).or_insert(report);
                }
                results::split(cases, reports, code, run)
            }
            Err(RunError::Fatal(error)) => Err(RunError::Fatal(error)),
            Err(error) if cases.len() > 1 => Err(results::early(cases, &early).unwrap_or(error)),
            Err(error) => Err(error),
        }
    }
}
