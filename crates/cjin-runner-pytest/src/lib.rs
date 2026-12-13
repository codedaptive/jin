//! Collect and run Python nodes.
use cjin_cases::{RunnerConfig, TestCase, TestKind};
use cjin_execution::{begin, execute, Command, Execution};
use cjin_rows::{DECL, LIST, STAT};
use cjin_runner::{Discovery, Runner, TestRun};
use std::time::Duration;
/// Uses the configured Python interpreter.
pub struct Pytest<'a>(pub Execution<'a>);
impl Runner for Pytest<'_> {
    fn list(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, String> {
        let ctx = &self.0;
        let python = runner.program.clone().unwrap_or_else(|| "python3".to_string());
        let args: Vec<String> =
            ["-m", "pytest", "--collect-only", "-q", "-p", "no:cacheprovider", root].iter().map(|s| s.to_string()).collect();
        let env = python_env(ctx);
        let run =
            ctx.tracer.trace(&python, &args, ctx.evaluator.top(), &ctx.config.caller_env, &env, Duration::from_secs(300), ctx.tools);
        if !run.unseen.is_empty() {
            return Err(format!("4:the tracer could not see {} while listing {root}.", run.unseen.join(", ")));
        }
        if !matches!(run.code, Some(0) | Some(5)) {
            let tail: Vec<&str> = run.output.lines().rev().take(20).collect();
            return Err(format!("Listing {root} failed ({}):\n{}", run.why, tail.into_iter().rev().collect::<Vec<_>>().join("\n")));
        }
        let tests = run
            .output
            .lines()
            .filter(|l| l.contains("::") && !l.starts_with(' '))
            .map(|l| format!("{}:{}", runner.name, l.trim()))
            .collect();
        let read = ctx.evaluator.rows_from_reads(&run.reads, &run.kinds, ctx.tracked);
        if let Some(file) = read.untracked.first() {
            let message = cjin_execution::untracked_read(&format!("Listing {root}"), file);
            return Err(format!("3:{message}"));
        }
        let mut rows = read.rows;
        rows.extend(ctx.evaluator.list_rows(root));
        rows.push(ctx.evaluator.now(DECL, &format!("version:{python} --version")));
        rows.push(ctx.evaluator.now(DECL, "platform"));
        Ok(Discovery { rows, tests, ignored: vec![] })
    }

    fn run(&self, case: &TestCase) -> Result<TestRun, String> {
        let ctx = &self.0;
        let started = begin(ctx);
        let TestKind::Pytest { node } = &case.kind else { return Err(format!("{} is not a pytest test", case.id)) };
        let runner = ctx.config.runner(&case.runner).ok_or_else(|| format!("no runner {}", case.runner))?;
        let mut rows = Vec::new();
        let python = runner.program.clone().unwrap_or_else(|| "python3".into());
        rows.push(ctx.evaluator.now(DECL, &format!("version:{python} --version")));
        std::fs::create_dir_all(ctx.state).map_err(|e| format!("4:cannot prepare pytest trace: {e}"))?;
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let scans = ctx.state.join(format!("scans-{}-{n}", std::process::id()));
        if scans.exists() {
            std::fs::remove_file(&scans).map_err(|e| format!("4:cannot clear old pytest trace: {e}"))?;
        }
        let args = ["-c", include_str!("inputs.py"), &scans.to_string_lossy(), "-p", "no:cacheprovider", "-q", node]
            .map(String::from)
            .to_vec();

        execute(
            ctx,
            case,
            started,
            Command { program: python, args, cwd: ctx.evaluator.top().to_owned(), env: python_env(ctx), rows, graph: None },
            |kinds| {
                // An interrupted run keeps the conservative listing. Opens always keep their contents.
                if let Ok(bytes) = std::fs::read(&scans) {
                    for path in bytes.split(|b| *b == 0).filter_map(|s| std::str::from_utf8(s).ok()) {
                        if let Some(kind) = kinds.get_mut(std::path::Path::new(path)) {
                            if *kind == LIST {
                                *kind = STAT;
                            }
                        }
                    }
                    let _ = std::fs::remove_file(scans);
                }
            },
        )
    }
}
/// What Python runs with: no bytecode written in the worktree, Jin's own bytecode folder.
fn python_env(ctx: &Execution<'_>) -> Vec<(String, String)> {
    vec![
        ("PYTHONDONTWRITEBYTECODE".into(), "1".into()),
        ("PYTHONPYCACHEPREFIX".into(), ctx.state.join("pycache").to_string_lossy().into_owned()),
    ]
}
