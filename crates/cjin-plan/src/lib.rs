//! Decide which tests need a run.
mod notice;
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
    // A disputed result must point to the observation that supplied the diagnostic.
    let result = observations.iter().rev().find(|o| o.outcome == outcome || (outcome == "disputed" && o.outcome != "pass"));
    let result_id = result.copied().unwrap_or(last).id.clone();
    Some(Answer { outcome: outcome.to_string(), result_id, message: String::new() })
}
/// Every current test, split: those a matching registration answers, and those that run, each with why (its
/// changed rows, or that it is new). `environment_only` is true when every test that runs changed only outside
/// the worktree.
#[derive(Default)]
pub struct Plan {
    /// Matching Cargo observations that predate traced build inputs, counted once per test.
    pub reopened: usize,
    pub answered: Vec<(TestCase, Answer)>,
    pub to_run: Vec<(TestCase, Vec<String>)>,
    /// Unanswered tests whose last refusal still applies, outside the launch budget.
    pub held: Vec<(TestCase, Vec<String>)>,
    /// Old diagnoses superseded by new inputs or a matching answer.
    pub retired: Vec<String>,
    pub estimate_ms: Vec<i64>,
    pub environment_only: bool,
    /// The old and current values needed for the environment refusal, grouped by changed input.
    environment: std::collections::BTreeMap<(String, String, String), usize>,
}
/// The plan for `tests`: the diff and lookup give the registrations a change touches; a test with an untouched
/// registration is answered from that registration's observations; the rest run.
pub fn plan(current: &dyn Fn(&cjin_rows::Row) -> String, db: &dyn Store, tests: Vec<TestCase>) -> Result<Plan, String> {
    let groups = db.all_groups()?;
    let evaluate = |row: &cjin_rows::Row| cjin_diff::current_hash(row, &groups, current);
    let affected = db.changed_registrations(&evaluate)?;
    let index = db.registrations_index()?;
    let observations = db.all_observations()?;
    let mut pending = db.pending_tests()?;
    let mut out = Plan { environment_only: true, ..Default::default() };
    for case in tests {
        let mut regs = index.get(&case.id).cloned().unwrap_or_default();
        let mut legacy = false;
        if matches!(case.kind, cjin_cases::TestKind::Cargo { .. }) {
            regs.retain(|(key, _, _)| {
                let compatible = key.starts_with(cjin_store::CARGO_EVIDENCE);
                let pair = (case.id.clone(), key.clone());
                legacy |= !compatible && !affected.contains(&pair) && observations.contains_key(&pair);
                compatible
            });
        }
        let matching: Vec<_> = regs
            .iter()
            .filter(|(key, _, _)| !affected.contains(&(case.id.clone(), key.clone())))
            .flat_map(|(key, _, _)| observations.get(&(case.id.clone(), key.clone())).into_iter().flatten())
            .collect();
        let answer = answer_of(&matching);
        if let Some((reason, inputs)) = pending.remove(&case.id) {
            let obsolete = notice::obsolete_refusal(&reason);
            if answer.is_none() && !obsolete && inputs.iter().all(|r| current(r) == r.hash) {
                out.held.push((case, vec![reason]));
                continue;
            }
            out.retired.push(case.id.clone());
        }
        if let Some(mut answer) = answer {
            if answer.outcome != "pass" {
                answer.message = db.output_for(&answer.result_id)?.unwrap_or_default();
            }
            out.answered.push((case, answer));
            continue;
        }
        let newest = regs.last();
        let changed = match newest {
            Some((key, _, _)) => db.rows_of(&case.id, key)?,
            None => Vec::new(),
        };
        let diff = cjin_diff::changed_members(&changed, &groups, &evaluate);
        let mut why: Vec<String> = if legacy {
            out.reopened += 1;
            out.environment_only = false;
            vec!["missing Cargo build inputs".into()]
        } else if diff.is_empty() {
            vec!["new test".into()]
        } else {
            diff.iter().map(|r| r.name.clone()).collect()
        };
        why.sort();
        why.dedup();
        out.environment_only &= !diff.is_empty() && diff.iter().all(|r| r.kind == OUT || r.kind == DECL);
        if out.environment_only {
            for row in &diff {
                let change = (row.name.clone(), row.hash.clone(), evaluate(row));
                *out.environment.entry(change).or_default() += 1;
            }
        }
        out.estimate_ms.push(newest.map_or(1000, |r| r.1));
        out.to_run.push((case, why));
    }
    out.environment_only &= !out.to_run.is_empty();
    Ok(out)
}
/// Recheck every answer against fresh inputs and observations. Keep matching peers and
/// their result IDs. Remember each late change against the inputs present after the edit.
pub fn recheck_answers(
    current: &dyn Fn(&cjin_rows::Row) -> String,
    db: &dyn Store,
    report: &mut cjin_report::Report,
) -> Result<(), String> {
    let answered = report.answered.iter().map(|(case, _)| case);
    let cases = answered.chain(report.ran.iter().map(|run| &run.case));
    let mut fresh = plan(current, db, cases.cloned().collect())?;
    if !fresh.to_run.is_empty() {
        let index = db.registrations_index()?;
        let groups = db.all_groups()?;
        for (case, why) in fresh.to_run {
            let reason = cjin_rows::changed_while(&why.join(", "), &case.id);
            if let Some((key, _, _)) = index.get(&case.id).and_then(|keys| keys.last()) {
                let mut inputs = cjin_diff::expand_groups(&db.rows_of(&case.id, key)?, &groups);
                for row in &mut inputs {
                    row.hash = current(row);
                }
                db.save_pending(&case.id, &reason, &inputs)?;
            }
            fresh.held.push((case, vec![reason]));
        }
    }
    let ids: std::collections::BTreeSet<_> = report.answered.iter().map(|(c, _)| &c.id).collect();
    report.answered = fresh.answered.into_iter().filter(|(c, _)| ids.contains(&c.id)).collect();
    if !fresh.held.is_empty() {
        let refused: std::collections::BTreeSet<_> = fresh.held.iter().map(|(c, _)| &c.id).collect();
        report.ran.retain(|r| !refused.contains(&r.case.id));
        let reasons = fresh.held.iter().flat_map(|(_, why)| why.iter().cloned());
        report.refusal = Some(report.refusal.take().into_iter().chain(reasons).collect::<Vec<_>>().join("\n"));
        report.pending.extend(fresh.held);
        report.remaining = report.pending.len();
    }
    Ok(())
}
