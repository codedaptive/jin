//! Answering picked tests from their stored results, reading only their history.
use crate::answer_of;
use cjin_cases::{TestCase, TestKind};
use cjin_report::Answer;
use cjin_rows::{Row, RowSource};
use cjin_store::{Store, CARGO_EVIDENCE};

/// The picked tests split into those a stored result answers, those held by a refusal whose inputs are unchanged,
/// and those that must run (each with why it was picked and its estimated milliseconds). A stored result answers when
/// every row of one of the test's registrations still holds; all such registrations are judged together. A cargo
/// registration from before build inputs were traced answers for nothing. A refusal whose inputs changed is retired.
pub(crate) struct Stored {
    pub answered: Vec<(TestCase, Answer)>,
    pub held: Vec<(TestCase, Vec<String>)>,
    pub to_run: Vec<(TestCase, Vec<String>)>,
    pub estimates: Vec<i64>,
    /// The rows of the registrations that answered, by test.
    pub rows: Vec<(String, Vec<Row>)>,
    /// The files whose cases ran apart last time, from the newest registrations of the tests to run.
    pub candidates: std::collections::BTreeSet<String>,
}

pub(crate) fn stored(store: &dyn Store, rows: &dyn RowSource, picked: Vec<(TestCase, Vec<String>)>) -> Result<Stored, String> {
    let ids: Vec<String> = picked.iter().map(|(case, _)| case.id.clone()).collect();
    let regs = store.registrations_of(&ids)?;
    let observations = store.observations_of(&ids)?;
    let groups = store.all_groups()?;
    let mut pending = store.pending_of(&ids)?;
    let current = |row: &Row| rows.current(row);
    let evaluate = |row: &Row| cjin_diff::current_hash(row, &groups, &current);
    let mut out = Stored { answered: Vec::new(), held: Vec::new(), to_run: Vec::new(), estimates: Vec::new(), rows: Vec::new(), candidates: Default::default() };
    let mut retired = Vec::new();
    for (case, why) in picked {
        let cargo = matches!(case.kind, TestKind::Cargo { .. });
        let mut seen = Vec::new();
        let mut held = Vec::new();
        for (key, rows) in regs.by_test.get(&case.id).into_iter().flatten() {
            if cargo && !key.starts_with(CARGO_EVIDENCE) || rows.iter().any(|row| evaluate(row) != row.hash) {
                continue;
            }
            let found: Vec<_> = observations.get(&(case.id.clone(), key.clone())).into_iter().flatten().collect();
            if !found.is_empty() {
                held.extend(cjin_diff::expand_groups(rows, &groups));
            }
            seen.extend(found);
        }
        match answer_of(&seen) {
            Some(mut answer) => {
                if answer.outcome != "pass" {
                    answer.message = store.output_for(&answer.result_id)?.unwrap_or_default();
                }
                out.rows.push((case.id.clone(), held));
                out.answered.push((case, answer));
            }
            None => {
                if let Some((reason, inputs)) = pending.remove(&case.id) {
                    if inputs.iter().all(|row| current(row) == row.hash) {
                        out.held.push((case, vec![reason]));
                        continue;
                    }
                    retired.push(case.id.clone());
                }
                let newest = regs.latest_key.get(&case.id).and_then(|key| regs.by_test.get(&case.id)?.get(key));
                out.candidates.extend(newest.into_iter().flatten().filter_map(|r| r.candidate().map(str::to_owned)));
                out.estimates.push(regs.duration_ms.get(&case.id).copied().unwrap_or(1000));
                out.to_run.push((case, why));
            }
        }
    }
    if !retired.is_empty() {
        store.clear_pending(&retired.iter().map(String::as_str).collect::<Vec<_>>())?;
    }
    Ok(out)
}
