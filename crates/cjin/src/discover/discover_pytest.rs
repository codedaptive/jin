//! Listing one pytest root.

use super::list_rows::list_rows;
use super::Discovery;
use crate::config::RunnerConfig;
use crate::context::Context;
use crate::rows::{rows_from_reads, DECL};
use crate::run::traced_with;
use std::time::Duration;

/// `pytest --collect-only -q <root>`, traced: its node ids, and as its registration the files collection read,
/// every folder under the root (so a new test file re-lists it) and the interpreter's version. A collection that
/// fails is an error, never read as deleted tests.
pub fn discover_pytest(ctx: &Context, runner: &RunnerConfig, root: &str) -> Result<Discovery, String> {
    let python = runner.program.clone().unwrap_or_else(|| "python3".to_string());
    let args: Vec<String> = ["-m", "pytest", "--collect-only", "-q", "-p", "no:cacheprovider", root].iter().map(|s| s.to_string()).collect();
    let env = python_env(ctx);
    let run = traced_with(&python, &args, &ctx.repo.top, &ctx.config.caller_env, &env, Duration::from_secs(300), ctx.tools.as_deref());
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

/// What Python runs with: no bytecode written in the worktree, Jin's own bytecode folder.
pub fn python_env(ctx: &Context) -> Vec<(String, String)> {
    vec![
        ("PYTHONDONTWRITEBYTECODE".into(), "1".into()),
        ("PYTHONPYCACHEPREFIX".into(), ctx.pycache().to_string_lossy().into_owned()),
    ]
}
