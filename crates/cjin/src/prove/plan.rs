//! Deciding which tests are answered and which run.

use super::{answer_of, Answer};
use crate::context::Context;
use crate::discover::TestCase;
use crate::rows::{DECL, OUT};
use crate::store::{all_observations, changed_registrations, registrations_index, rows_of};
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

/// The plan for `tests`: the diff and lookup give the registrations a change touches; a test with an untouched
/// registration is answered from that registration's observations; the rest run.
pub fn plan(ctx: &Context, db: &Db, tests: Vec<TestCase>) -> Result<Plan, String> {
    let groups = crate::store::all_groups(db)?;
    ctx.evaluator.add_groups(groups.clone());
    let affected = changed_registrations(db, &ctx.evaluator)?;
    let index = registrations_index(db)?;
    let observations = all_observations(db)?;
    let mut out = Plan { answered: Vec::new(), to_run: Vec::new(), estimate_ms: Vec::new(), environment_only: true };
    for case in tests {
        let regs = index.get(&case.id).cloned().unwrap_or_default();
        let matching: Vec<_> = regs
            .iter()
            .filter(|(key, _, _)| !affected.contains(&(case.id.clone(), key.clone())))
            .flat_map(|(key, _, _)| observations.get(&(case.id.clone(), key.clone())).into_iter().flatten())
            .collect();
        if let Some(answer) = answer_of(&matching) {
            out.answered.push((case, answer));
            continue;
        }
        let newest = regs.last();
        let changed = match newest {
            Some((key, _, _)) => rows_of(db, &case.id, key)?,
            None => Vec::new(),
        };
        let diff = crate::rows::changed_members(&changed, &groups, &ctx.evaluator);
        let mut why: Vec<String> = if diff.is_empty() { vec!["new test".into()] } else { diff.iter().map(|r| r.name.clone()).collect() };
        why.sort();
        why.dedup();
        out.environment_only &= !diff.is_empty() && diff.iter().all(|r| r.kind == OUT || r.kind == DECL);
        out.estimate_ms.push(newest.map_or(1000, |r| r.1));
        out.to_run.push((case, why));
    }
    if out.to_run.is_empty() {
        out.environment_only = false;
    }
    Ok(out)
}
