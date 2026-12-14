//! Running the planned tests one at a time.

use crate::context::Context;
use cjin_cases::TestCase;
use cjin_diff::registration_key;
use cjin_evaluator::platform;
use cjin_limits::WALL;
use cjin_report::Ran;
use cjin_runner::TestRun;
use cjin_store::*;

use std::time::Instant;

/// Only completed runs supply reports and depth feedback.
#[derive(Default)]
pub(super) struct Batch {
    pub ran: Vec<Ran>,
    pub imports: ImportsByTest,
    pub left: usize,
    pub refusals: Vec<String>,
}

/// Runs `cases` in order and records each in its own transaction. Stops before a test that could not finish
/// inside the wall (`WALL`); the tests left are returned. A run Jin must not record (a tracer that could not see,
/// an untracked read) is reported as a refusal and not recorded.
pub(super) fn run_planned(
    runners: &crate::runners::Runners,
    ctx: &Context,
    db: &dyn Store,
    cases: &[(TestCase, Vec<String>)],
    started: Instant,
) -> Result<Batch, String> {
    let mut batch = Batch::default();
    for (n, (case, why)) in cases.iter().enumerate() {
        if started.elapsed() + cjin_limits::TEST_DEADLINE > WALL {
            batch.left = cases.len() - n;
            break;
        }
        let run =
            runners.select(&ctx.config.runner(&case.runner).ok_or_else(|| format!("no runner {}", case.runner))?.kind).run(case)?;
        if let Some(why) = run.refused {
            batch.refusals.push(why);
            continue;
        }
        let result_id = record(db, case, &run)?;
        let seconds = run.duration_ms as f64 / 1000.0;
        if !run.imports.is_empty() {
            batch.imports.insert(case.id.clone(), run.imports);
        }
        batch.ran.push(Ran {
            case: case.clone(),
            outcome: run.outcome,
            why_error: run.why,
            seconds,
            result_id,
            output: run.output,
            rows: run.rows.iter().cloned().chain(run.group.iter().flat_map(|g| g.2.iter().cloned())).collect(),
            why: why.clone(),
            duration_ms: run.duration_ms,
        });
    }
    Ok(batch)
}

/// Records the run and, for an error, a finding.
fn record(db: &dyn Store, case: &TestCase, run: &TestRun) -> Result<String, String> {
    let key = registration_key(&run.rows);
    let saved = SavedRun {
        test: &case.id,
        key: &key,
        rows: &run.rows,
        imports: &run.imports,
        duration_ms: run.duration_ms,
        platform: &platform(),
        outcome: &run.outcome,
        output: &run.output,
        caller: "cjin",
        group: run.group.as_ref().map(|(n, h, m)| (n.as_str(), h.as_str(), m.as_slice())),
    };
    let id = db.save_run(&saved)?;
    let file = vec![case.file()];
    if run.outcome == "error" {
        db.save_finding("error", &case.id, &file, &format!("{}: {}", case.id, run.why))?;
    }
    Ok(id)
}
