//! Decide which tests need a run.
use cjin_cases::TestCase;
use cjin_report::Answer;
use cjin_rows::{DECL, OUT};
use cjin_store::{Observation, Store};
/// The answer from `observations` (all matching registrations together): a pass and a fail or error among them
/// is a dispute; otherwise a fail or error wins over a pass; None when there is none.
pub fn answer_of(observations: &[&Observation]) -> Option<Answer> {
    let last = observations.last()?;
    let has = |o: &str| observations.iter().any(|x| x.outcome == o);
    let outcome = match (has("pass"), has("fail"), has("error")) {
        (true, true, _) | (true, _, true) => "disputed",
        (_, true, _) => "fail",
        (_, _, true) => "error",
        _ => "pass",
    };
    Some(Answer { outcome: outcome.to_string(), result_id: last.id.clone() })
}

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
pub fn plan(current: &dyn Fn(&cjin_rows::Row) -> String, db: &dyn Store, tests: Vec<TestCase>) -> Result<Plan, String> {
    let groups = db.all_groups()?;
    let evaluate = |row: &cjin_rows::Row| cjin_diff::current_hash(row, &groups, current);
    let affected = db.changed_registrations(&evaluate)?;
    let index = db.registrations_index()?;
    let observations = db.all_observations()?;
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
            Some((key, _, _)) => db.rows_of(&case.id, key)?,
            None => Vec::new(),
        };
        let diff = cjin_diff::changed_members(&changed, &groups, &evaluate);
        let mut why: Vec<String> =
            if diff.is_empty() { vec!["new test".into()] } else { diff.iter().map(|r| r.name.clone()).collect() };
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
