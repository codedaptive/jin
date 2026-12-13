//! Deciding which tests are answered and which run.

use super::{answer_of, Answer};
use crate::context::Context;
use crate::discover::TestCase;
use crate::rows::{diff_rows, Row, OUT, DECL};
use crate::store::{all_observations, all_registrations};
use ccsrv_db::Db;

/// Every current test, split: those a matching registration answers, and those that run, each with why (its
/// changed rows, or that it is new). `environment_only` is true when every test that runs changed only outside
/// the worktree.
pub struct Plan {
    pub answered: Vec<(TestCase, Answer)>,
    pub to_run: Vec<(TestCase, Vec<String>)>,
    pub estimate_ms: Vec<i64>,
    pub environment_only: bool,
}

/// The plan for `tests` against the database and the tree now.
pub fn plan(ctx: &Context, db: &Db, tests: Vec<TestCase>) -> Result<Plan, String> {
    let registrations = all_registrations(db)?;
    let observations = all_observations(db)?;
    let mut out = Plan { answered: Vec::new(), to_run: Vec::new(), estimate_ms: Vec::new(), environment_only: true };
    for case in tests {
        let regs = registrations.by_test.get(&case.id);
        let mut matching = Vec::new();
        let mut changed: Vec<&Row> = Vec::new();
        for (key, rows) in regs.into_iter().flatten() {
            let diff = diff_rows(rows, &ctx.evaluator);
            if !rows.is_empty() && diff.is_empty() {
                matching.extend(observations.get(&(case.id.clone(), key.clone())).into_iter().flatten());
            } else if changed.is_empty() || diff.len() < changed.len() {
                changed = diff;
            }
        }
        match answer_of(&matching) {
            Some(answer) => out.answered.push((case, answer)),
            None => {
                let why: Vec<String> = if changed.is_empty() { vec!["new test".into()] } else { changed.iter().map(|r| r.name.clone()).collect() };
                out.environment_only &= !changed.is_empty() && changed.iter().all(|r| r.kind == OUT || r.kind == DECL);
                out.estimate_ms.push(*registrations.duration_ms.get(&case.id).unwrap_or(&1000));
                out.to_run.push((case, why));
            }
        }
    }
    if out.to_run.is_empty() {
        out.environment_only = false;
    }
    Ok(out)
}
