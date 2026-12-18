//! Collect and run Python nodes.
use cjin_cases::{RunnerConfig, TestCase, TestKind};
use cjin_execution::{begin, execute, Command, Execution, Refused};
mod node_selection;
mod scans;
mod results;
mod trace;
mod packages;
pub use packages::packages;
mod pytest;
mod pytest_bridge;
pub use pytest::Pytest;
pub use pytest_bridge::Pytest;
use cjin_rows::{session, DECL};
use cjin_runner::{Discovery, ListingError, RunError, Runner, TestRun};
use std::time::Duration;
/// Python source for programs that produce the pytest runner's scan records.
pub const SCAN_WRITER: &str = include_str!("writer.py");

impl Runner for Pytest<'_> {
    fn list(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        let ctx = &self.ctx;
        let python = runner.program.clone().unwrap_or_else(|| "python3".to_string());
        let script = [bootstrap(ctx), include_str!("collect.py").into()].join("\n");
        let target = if root.is_empty() { "." } else { root };
        let args: Vec<String> =
            ["-c", &script, "--collect-only", "--rootdir=.", "-q", "-p", "no:cacheprovider", target]
                .iter()
                .map(|s| s.to_string())
                .collect();
        let env = python_env(ctx);
        let mut run = ctx.tracer.trace(
            &python,
            &args,
            ctx.evaluator.top(),
            &session::inherited(&ctx.config.caller_env, true),
            &env,
            cjin_runner::build_limit().0.min(Duration::from_secs(300)),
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
        let met = cjin_execution::take_protected(&mut run.unseen);
        self.protected.lock().unwrap_or_else(|e| e.into_inner()).extend(met);
        if !run.unseen.is_empty() {
            return Err(pending(format!("the tracer could not see {} while listing {root}.", run.unseen.join(", ")), true));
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
        for data in run.output.lines().filter_map(|line| line.strip_prefix("CJIN_ENV ")) {
            session_rows(ctx, data, &mut rows).map_err(|message| pending(message, true))?;
        }
        rows.extend(session::common(&ctx.config.caller_env).map(|key| ctx.evaluator.now(cjin_rows::ENV, key)));
        rows.push(ctx.evaluator.now(DECL, "platform"));
        Ok(Discovery { rows, tests, ignored: vec![] })
    }

    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        let case = cases.first().ok_or_else(|| "empty pytest selection".to_string())?;
        let runner = self.ctx.config.runner(&case.runner).ok_or_else(|| format!("no runner {}", case.runner))?;
        let nodes = cases.iter().map(|c| match &c.kind {
            TestKind::Pytest { node } if c.runner == case.runner && c.file() == case.file() => Ok(node.clone()),
            _ => Err(format!("{} is outside the selected pytest file", c.id)),
        }).collect::<Result<Vec<_>, _>>()?;
        self.trace(runner, cases, nodes)
    }
}
/// What Python runs with: no bytecode written in the worktree, Jin's own bytecode folder.
fn python_env(ctx: &Execution<'_>) -> Vec<(String, String)> {
    vec![
        ("PYTHONDONTWRITEBYTECODE".into(), "1".into()),
        ("PYTHONPYCACHEPREFIX".into(), ctx.state.join("pycache").to_string_lossy().into_owned()),
    ]
}

/// Pass names only in the script. Values still require a caller_env declaration.
fn bootstrap(ctx: &Execution<'_>) -> String {
    let names: Vec<_> = ctx.config.caller_env.iter()
        .filter(|name| session::lookup(name)).collect();
    let names = serde_json::to_string(&names).unwrap();
    format!("{}\nsession_reads = observe_session({names})", include_str!("environment.py"))
}

/// A lookup of an absent key is also evidence. TMPDIR always names the test's own scratch space.
fn session_rows(ctx: &Execution<'_>, data: &str, rows: &mut Vec<cjin_rows::Row>) -> Result<(), String> {
    let names: Vec<String> = serde_json::from_str(data).map_err(|_| "invalid pytest environment reads")?;
    for name in names {
        if session::lookup(&name) && !name.contains(['=', '\0']) {
            rows.push(ctx.evaluator.now(session::READ, &name));
        }
    }
    Ok(())
}
