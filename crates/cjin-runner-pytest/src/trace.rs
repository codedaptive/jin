use super::*;

impl Pytest<'_> {
    pub(super) fn trace(&self, runner: &RunnerConfig, cases: &[&TestCase], nodes: Vec<String>) -> Result<Vec<TestRun>, RunError> {
        let ctx = &self.ctx;
        let case = cases[0];
        let started = begin(ctx);
        let python = runner.program.clone().unwrap_or_else(|| "python3".into());
        let launcher = python.clone();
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
            &bootstrap(ctx), SCAN_WRITER, include_str!("stop.py"),
            include_str!("reports.py"), &parent, include_str!("inputs.py"),
        ].join("\n");
        let (file, text) = node_selection::node_selection(&nodes);
        let selected = scans.with_extension("nodes");
        std::fs::write(&selected, text).map_err(|e| {
            let _ = std::fs::remove_file(&selected);
            format!("4:cannot prepare pytest trace: {e}")
        })?;
        let args = vec![
            "-c".into(),
            script,
            scans.to_string_lossy().into_owned(),
            limits(cases.len()),
            selected.to_string_lossy().into_owned(),
            "-p".into(),
            "no:cacheprovider".into(),
            "--rootdir=.".into(),
            "-q".into(),
            file.clone(),
        ];
        let failed = std::path::PathBuf::from(format!("{}.failed", scans.display()));
        let stop = std::path::PathBuf::from(format!("{}.stop", scans.display()));
        let _ = std::fs::remove_file(&failed);
        let _ = std::fs::remove_file(&stop);
        let mut reports = results::Reports::new();
        let mut code = None;
        let mut sent = false;
        let mut unscanned = None;
        let record_note = |note: &str| {
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(note.to_owned());
        };
        let ids = cases.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
        let result = execute(
            ctx,
            case,
            started,
            Command {
                tests: ids.clone(),
                program: python, cases: cases.len(), args, cwd: ctx.evaluator.top().to_owned(), env: python_env(ctx), rows: Vec::new(),
                graph: None, quiet: None, grace: if cases.len() > 1 { SELF_STOP_ALLOWANCE } else { std::time::Duration::ZERO },
                untracked: Vec::new(),
            },
            |mut trace| {
                code = trace.code;
                sent = trace.stop == Some(cjin_execution::Stop::Bound);
                if let Err(error) = scans::read(&scans, &mut trace, &mut reports, ctx) {
                    if results::early(cases, &results::read_failed(&failed)).is_none() {
                        return Err(error);
                    }
                    reports.clear();
                    unscanned = Some(error);
                    return Ok(());
                }
                let top = ctx.evaluator.top();
                let top = std::fs::canonicalize(top).unwrap_or_else(|_| top.to_owned());
                let parents = trace.processes.values().map(|process| process.parent);
                if let Some(line) = test_file_unread::test_file_unread(&top, &file, &ids, pid, parents, trace.reads) {
                    let images = trace.processes.values().filter(|process| process.parent == pid).map(|process| process.image.as_path());
                    if root_lost(trace.unseen, images, &launcher, &top) {
                        trace.built.extend(cjin_execution::widest_cover(ctx));
                    } else {
                        trace.inputs_not_known.push(line);
                    }
                }
                Ok(())
            },
            &|program| {
                self.protected.lock().unwrap_or_else(|e| e.into_inner()).insert(program.to_owned());
            },
            &record_note,
            &record_note,
        );
        let _ = std::fs::remove_file(&selected);
        let early = results::read_failed(&failed);
        let _ = std::fs::remove_file(&failed);
        let stopped = std::fs::read_to_string(&stop).ok();
        let _ = std::fs::remove_file(&stop);
        match (result, unscanned) {
            (Ok(run), Some(error)) => Err(results::unscanned(cases, &early, &run, &error, stopped.as_deref()).unwrap_or_else(|| RunError::unknown(&case.id))),
            (Ok(run), None) => {
                for (node, report) in early {
                    reports.entry(node).or_insert(report);
                }
                results::split(cases, reports, code, run, stopped.as_deref().or(sent.then_some("sent")))
            }
            (Err(refused), _) => Err(results::refused(cases, &early, *refused, stopped.as_deref())),
        }
    }
}

const SELF_STOP_ALLOWANCE: std::time::Duration = std::time::Duration::from_secs(5);

fn root_lost<'a>(
    unseen: &[String], images: impl Iterator<Item = &'a std::path::Path>, program: &str, top: &std::path::Path,
) -> bool {
    let images: Vec<_> = images.collect();
    let launcher = std::path::Path::new(program);
    let bare = launcher.components().count() == 1;
    unseen.iter().filter_map(|entry| entry.strip_suffix(" (ReadLost)")).map(std::path::Path::new).any(|lost| {
        images.contains(&lost) || if bare { lost.file_name() == Some(launcher.as_os_str()) } else { top.join(launcher) == lost }
    })
}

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
