//! Answering picked tests from their stored results, reading only their history.
use crate::answer_of;
use cjin_cases::{TestCase, TestKind};
use cjin_report::Answer;
use cjin_rows::{Row, RowSource};
use cjin_store::{Store, CARGO_EVIDENCE};

/// The picked tests split into those a stored result answers and those that must run (each with why it was picked
/// and its estimated milliseconds). A stored result answers when every row of one of the test's registrations still
/// holds; all such registrations are judged together. A cargo registration from before build inputs were traced
/// answers for nothing.
pub(crate) struct Stored {
    pub answered: Vec<(TestCase, Answer)>,
    pub to_run: Vec<(TestCase, Vec<String>)>,
    pub estimates: Vec<i64>,
    /// The rows of the registrations that answered, by test.
    pub rows: Vec<(String, Vec<Row>)>,
}

pub(crate) fn stored(store: &dyn Store, rows: &dyn RowSource, picked: Vec<(TestCase, Vec<String>)>) -> Result<Stored, String> {
    let ids: Vec<String> = picked.iter().map(|(case, _)| case.id.clone()).collect();
    let regs = store.registrations_of(&ids)?;
    let observations = store.observations_of(&ids)?;
    let groups = store.all_groups()?;
    let current = |row: &Row| rows.current(row);
    let evaluate = |row: &Row| cjin_diff::current_hash(row, &groups, &current);
    let mut out = Stored { answered: Vec::new(), to_run: Vec::new(), estimates: Vec::new(), rows: Vec::new() };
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
                out.estimates.push(regs.duration_ms.get(&case.id).copied().unwrap_or(1000));
                out.to_run.push((case, why));
            }
        }
    }
    Ok(out)
}
