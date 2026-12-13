//! `cjin proven`: whether every test is proven, running and writing nothing.

use crate::context::open_context;
use crate::discover::TestCase;
use crate::prove::plan;
use crate::rows::diff_rows;
use crate::store::{inventories_of, open_store};
use ccsrv_db::OpenMode;

/// Exit 0 when every test of the worktree has a matching, undisputed pass; 1 when one does not (or a discovery
/// source changed); 4 when it cannot answer. Only the worktree as it is: a commit other than a clean HEAD is not
/// answered yet (exit 4).
pub fn proven(args: &[String]) -> i32 {
    let json = args.iter().any(|a| a == "--json");
    match proven_inner(args) {
        Ok((code, why)) => {
            if json { println!("{}", serde_json::json!({"exit": code, "why": why})) } else { println!("{why}") }
            code
        }
        Err(e) => {
            eprintln!("cjin: {}", e.trim_start_matches("4:"));
            4
        }
    }
}

fn proven_inner(args: &[String]) -> Result<(i32, String), String> {
    let ctx = open_context()?;
    if let Some(commit) = args.iter().find(|a| !a.starts_with("--")) {
        let head = crate::repo::git_lines(&ctx.repo.top, &["rev-parse", "HEAD"])?;
        let dirty = !crate::repo::git_lines(&ctx.repo.top, &["status", "--porcelain", "--untracked-files=no"])?.is_empty();
        let wanted = crate::repo::git_lines(&ctx.repo.top, &["rev-parse", commit])?;
        if head != wanted || dirty {
            return Err(format!("4:proven at {commit} needs that commit checked out with no changes; other commits are not answered yet."));
        }
    }
    let db = open_store(&ctx.repo.id, OpenMode::ReadOnly).map_err(|e| format!("4:{e}"))?;
    let mut tests = Vec::new();
    for runner in &ctx.config.runners {
        for root in &runner.roots {
            let source = format!("{}:{root}", runner.name);
            let stored = inventories_of(&db, &source)?;
            let Some(inv) = stored.into_iter().find(|i| !i.rows.is_empty() && diff_rows(&i.rows, &ctx.evaluator).is_empty()) else {
                return Ok((1, format!("not proven: the tests of {source} changed since they were listed.")));
            };
            tests.extend(inv.tests.iter().filter_map(|id| TestCase::parse(id, runner)));
        }
    }
    let planned = plan(&ctx, &db, tests)?;
    if let Some((case, why)) = planned.to_run.first() {
        return Ok((1, format!("not proven: {} must run ({}); {} tests in all.", case.id, why.join(", "), planned.to_run.len())));
    }
    if let Some((case, answer)) = planned.answered.iter().find(|(_, a)| a.outcome != "pass") {
        return Ok((1, format!("not proven: {} is {} (result {}).", case.id, answer.outcome, answer.result_id)));
    }
    Ok((0, format!("proven: {} tests pass.", planned.answered.len())))
}
