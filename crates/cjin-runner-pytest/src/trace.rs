use super::*;

impl Pytest<'_> {
    pub(super) fn trace(&self, runner: &RunnerConfig, cases: &[&TestCase], nodes: Vec<String>) -> Result<Vec<TestRun>, RunError> {
        let ctx = &self.ctx;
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
        let script = [
            &bootstrap(ctx), SCAN_WRITER, include_str!("stop.py"),
            include_str!("reports.py"), include_str!("inputs.py"),
        ].join("\n");
        let (file, text) = node_selection::node_selection(&nodes);
        let selected = scans.with_extension("nodes");
        let script_path = std::path::PathBuf::from(format!("{}.script", scans.display()));
        std::fs::write(&selected, text).and_then(|_| script_file::script_file(&script_path, &script)).map_err(|e| {
            let _ = std::fs::remove_file(&selected);
            format!("4:cannot prepare pytest trace: {e}")
        })?;
        let args = vec![
            script_path.to_string_lossy().into_owned(),
            scans.to_string_lossy().into_owned(),
            limits(cases.len()),
            selected.to_string_lossy().into_owned(),
            "-p".into(),
            "no:cacheprovider".into(),
            "--rootdir=.".into(),
            "-q".into(),
            file,
        ];
        let failed = std::path::PathBuf::from(format!("{}.failed", scans.display()));
        let stop = std::path::PathBuf::from(format!("{}.stop", scans.display()));
        let told = std::path::PathBuf::from(format!("{}.told", scans.display()));
        let owner = scans.with_extension("owner");
        let _ = std::fs::remove_file(&failed);
        let _ = std::fs::remove_file(&stop);
        let _ = std::fs::remove_file(&told);
        let _ = std::fs::remove_file(&owner);
        let mut reports = results::Reports::new();
        let mut versions = None;
        let mut code = None;
        let (mut cut, mut ended) = (None, None);
        let mut unscanned = None;
        let record_note = |note: &str| {
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(note.to_owned());
        };
        let file = self.file_of(case)?;
        if let Err(error) = ctx.permit.start(cases) {
            let _ = std::fs::remove_file(&selected);
            let _ = std::fs::remove_file(script_path);
            return Err(error);
        }
        let result = told_on_stop::told_on_stop(&told, || execute(
            ctx,
            case,
            started,
            Command {
                program: python.into(), tool_run: true, cases: cases.len(), ids: cases.iter().map(|c| c.id.clone()).collect(), file,
                args, cwd: ctx.evaluator.top().to_owned(), env: python_env(ctx), rows: Vec::new(),
                graph: None, grace: if cases.len() > 1 { SELF_STOP_ALLOWANCE } else { std::time::Duration::ZERO },
                untracked: Vec::new(), rewrites: None,
            },
            |trace| {
                code = trace.code;
                ended = trace.ended;
                if let Some(cjin_execution::Stop::Cut(kind)) = trace.stop {
                    cut = Some(kind);
                }
                scans::read(&scans, trace, &mut reports, ctx, &mut versions).or_else(|error| {
                    let seen = results::read_failed(&failed);
                    if !cases.iter().any(|case| matches!(&case.kind, TestKind::Pytest { node } if seen.contains_key(node))) {
                        return Err(error);
                    }
                    reports.clear();
                    unscanned = Some(error);
                    Ok(())
                })
            },
            &|program| {
                self.protected.lock().unwrap_or_else(|e| e.into_inner()).insert(program.to_owned());
            },
            &record_note,
            &record_note,
        ));
        let _ = std::fs::remove_file(&selected);
        let _ = std::fs::remove_file(script_path);
        self.learn_versions(runner, self.runner_root(runner, &case.file()), versions);
        let early = results::read_failed(&failed);
        let _ = std::fs::remove_file(&failed);
        let ended_by = std::fs::read_to_string(&stop).ok();
        let _ = std::fs::remove_file(&stop);
        let _ = std::fs::remove_file(&told);
        let _ = std::fs::remove_file(&owner);
        match (result, unscanned) {
            (Ok(run), Some(error)) => Err(results::unscanned(cases, &early, &run, &error).unwrap_or_else(|| RunError::unknown(&case.id))),
            (Ok(run), None) => {
                for (node, report) in early {
                    reports.entry(node).or_insert(report);
                }
                let kind = run_kind::run_kind(cut, ended, ended_by.as_deref());
                results::split(cases, reports, code, run, kind, ended_by.is_some())
            }
            (Err(refused), _) => Err(results::refused(cases, &early, *refused)),
        }
    }
}

const SELF_STOP_ALLOWANCE: std::time::Duration = std::time::Duration::from_secs(5);

fn limits(cases: usize) -> String {
    if cases < 2 {
        return "none,none".into();
    }
    let bound = cjin_runner::deadline().map_or("none".to_string(), |end| {
        let left = end.saturating_duration_since(std::time::Instant::now());
        let at = std::time::SystemTime::now() + left;
        format!("{:.3}", at.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs_f64())
    });
    format!("{bound},{}", cjin_runner::test_deadline().as_secs())
}
