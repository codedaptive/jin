//! Collect and run Python nodes.
use cjin_cases::{RunnerConfig, TestCase, TestKind};
use cjin_execution::{begin, execute, list_rows, rows_from_reads, Command, Context};
use cjin_rows::DECL;
use cjin_runner::{Discovery, Runner, TestRun};
use std::time::Duration;
/// Uses the configured Python interpreter.
pub struct Pytest<'a>(pub &'a Context);
impl Runner for Pytest<'_> {
    fn list(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, String> {
        let ctx = self.0;
        let python = runner.program.clone().unwrap_or_else(|| "python3".to_string());
        let args: Vec<String> =
            ["-m", "pytest", "--collect-only", "-q", "-p", "no:cacheprovider", root].iter().map(|s| s.to_string()).collect();
        let env = python_env(ctx);
        let run = ctx.tracer.trace(
            &python,
            &args,
            &ctx.repo.top,
            &ctx.config.caller_env,
            &env,
            Duration::from_secs(300),
            ctx.tools.as_deref(),
        );
        if !run.unseen.is_empty() {
            return Err(format!("4:the tracer could not see {} while listing {root}.", run.unseen.join(", ")));
        }
        if !matches!(run.code, Some(0) | Some(5)) {
            let tail: Vec<&str> = run.output.lines().rev().take(20).collect();
            return Err(format!(
                "Listing {root} failed ({}):\n{}",
                run.why,
                tail.into_iter().rev().collect::<Vec<_>>().join("\n")
            ));
        }
        let tests = run
            .output
            .lines()
            .filter(|l| l.contains("::") && !l.starts_with(' '))
            .map(|l| format!("{}:{}", runner.name, l.trim()))
            .collect();
        let read = rows_from_reads(&run.reads, &run.kinds, &ctx.evaluator, &ctx.tracked, &[ctx.pycache()]);
        if let Some(file) = read.untracked.first() {
            return Err(format!("Listing {root} read {file}, which git does not track. Add it, or stop reading it."));
        }
        let mut rows = read.rows;
        rows.extend(list_rows(root, &ctx.evaluator));
        rows.push(ctx.evaluator.now(DECL, format!("version:{python} --version")));
        rows.push(ctx.evaluator.now(DECL, "platform"));
        Ok(Discovery { rows, tests })
    }

    fn run(&self, case: &TestCase) -> Result<TestRun, String> {
        let ctx = self.0;
        let started = begin(ctx);
        let TestKind::Pytest { node } = &case.kind else { return Err(format!("{} is not a pytest test", case.id)) };
        let runner = ctx.runner(&case.runner).ok_or_else(|| format!("no runner {}", case.runner))?;
        let mut rows = Vec::new();
        let python = runner.program.clone().unwrap_or_else(|| "python3".into());
        rows.push(ctx.evaluator.now(DECL, format!("version:{python} --version")));
        let args = ["-m", "pytest", "-p", "no:cacheprovider", "-q", node.as_str()].map(String::from).to_vec();

        execute(
            ctx,
            case,
            started,
            Command {
                program: python,
                args,
                cwd: ctx.repo.top.clone(),
                env: python_env(ctx),
                skip: vec![ctx.pycache()],
                rows,
                graph: None,
            },
        )
    }
}
/// What Python runs with: no bytecode written in the worktree, Jin's own bytecode folder.
fn python_env(ctx: &Context) -> Vec<(String, String)> {
    vec![
        ("PYTHONDONTWRITEBYTECODE".into(), "1".into()),
        ("PYTHONPYCACHEPREFIX".into(), ctx.pycache().to_string_lossy().into_owned()),
    ]
}
