//! Collect and run Python nodes.
use cjin_cases::{RunnerConfig, TestCase, TestKind};
use cjin_execution::{begin, execute, Command, Execution};
mod scans;
use cjin_rows::DECL;
use cjin_runner::{Discovery, ListingError, RunError, Runner, TestRun};
use std::time::Duration;
/// Python source for programs that produce the pytest runner's scan records.
pub const SCAN_WRITER: &str = include_str!("writer.py");

/// Uses the configured Python interpreter.
pub struct Pytest<'a>(pub Execution<'a>);
impl Runner for Pytest<'_> {
    fn list(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        let ctx = &self.0;
        let python = runner.program.clone().unwrap_or_else(|| "python3".to_string());
        let args: Vec<String> =
            ["-c", concat!(include_str!("environment.py"), "\n", include_str!("collect.py")), "--collect-only", "--rootdir=.", "-q", "-p", "no:cacheprovider", root]
                .iter()
                .map(|s| s.to_string())
                .collect();
        let env = python_env(ctx);
        let mut run = ctx.tracer.trace(
            &python,
            &args,
            ctx.evaluator.top(),
            &ctx.config.caller_env,
            &env,
            Duration::from_secs(300),
            ctx.tools,
        );
        let tests: Vec<_> = run
            .output
            .lines()
            .filter_map(|line| line.strip_prefix("CJIN_NODE "))
            .map(|l| format!("{}:{l}", runner.name))
            .collect();
        let pending = |message, tracer_fault| ListingError::Pending { message, tracer_fault, tests: tests.clone() };
        if let Some(error) = cjin_execution::startup_error(root, &run.unseen) {
            return Err(error.into());
        }
        let mut rows = Vec::new();
        ctx.register_utilities(&mut run, &mut rows);
        if !run.unseen.is_empty() {
            let fault = run.unseen.iter().any(|cause| !cause.ends_with(" (Protected)"));
            return Err(pending(format!("the tracer could not see {} while listing {root}.", run.unseen.join(", ")), fault));
        }
        if !run.leftovers.is_empty() {
            return Err(pending(format!("Listing {root} left child processes running {:?}.", run.leftovers), false));
        }
        if !matches!(run.code, Some(0) | Some(5)) {
            let tail: Vec<&str> = run.output.lines().rev().take(20).collect();
            return Err(pending(format!(
                "Listing {root} failed ({}):\n{}", run.why, tail.into_iter().rev().collect::<Vec<_>>().join("\n")
            ), true));
        }
        let count = run.output.lines().find_map(|l| l.strip_prefix("CJIN_COUNT ")?.parse::<usize>().ok());
        if count != Some(tests.len()) {
            return Err(pending(format!("incomplete pytest listing for {root}."), true));
        }
        let read = ctx.read_rows(&run);
        if let Some(file) = read.untracked.first() {
            let message = cjin_execution::untracked_read(&format!("Listing {root}"), file);
            return Err(pending(message, false));
        }
        rows.extend(read.rows);
        rows.extend(ctx.evaluator.list_rows(root));
        rows.extend(ctx.config.caller_env.iter().map(|key| ctx.evaluator.now(cjin_rows::ENV, key)));
        rows.push(ctx.evaluator.now(DECL, &format!("version:{python} --version")));
        rows.push(ctx.evaluator.now(DECL, "platform"));
        Ok(Discovery { rows, tests, ignored: vec![] })
    }

    fn run(&self, case: &TestCase) -> Result<TestRun, RunError> {
        let ctx = &self.0;
        let started = begin(ctx);
        let TestKind::Pytest { node } = &case.kind else {
            return Err(format!("{} is not a pytest test", case.id).into());
        };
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
        let parent = format!("scan_parent = {}", std::process::id());
        let script = [
            include_str!("environment.py"), include_str!("imports.py"), SCAN_WRITER, &parent, include_str!("inputs.py"),
        ].join("\n");
        let args = vec![
            "-c".into(),
            script,
            scans.to_string_lossy().into_owned(),
            "-p".into(),
            "no:cacheprovider".into(),
            "--rootdir=.".into(),
            "-q".into(),
            node.clone(),
        ];

        let mut imports = Vec::new();
        let mut result = execute(
            ctx,
            case,
            started,
            Command { program: python, args, cwd: ctx.evaluator.top().to_owned(), env: python_env(ctx), rows, graph: None },
            |trace| {
                imports = scans::read(&scans, trace)?;
                Ok(())
            },
        )?;
        result.imports = scans::registered(&result.rows, imports, ctx.evaluator.top(), &ctx.config.outside);
        Ok(result)
    }
}
/// What Python runs with: no bytecode written in the worktree, Jin's own bytecode folder.
fn python_env(ctx: &Execution<'_>) -> Vec<(String, String)> {
    vec![
        ("PYTHONDONTWRITEBYTECODE".into(), "1".into()),
        ("PYTHONPYCACHEPREFIX".into(), ctx.state.join("pycache").to_string_lossy().into_owned()),
    ]
}
