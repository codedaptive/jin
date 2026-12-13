//! Running the planned tests one at a time.

use super::limits::WALL;
use super::report::Ran;
use crate::context::Context;
use crate::discover::TestCase;
use crate::repo::platform;
use crate::rows::{registration_key, WT};
use crate::run::{run_test, TestRun};
use crate::store::{save_finding, save_run, SavedRun};
use ccsrv_db::Db;
use std::time::Instant;

/// Runs `cases` in order and records each in its own transaction. Stops before a test that could not finish
/// inside the wall (`WALL`); the tests left are returned. A run Jin must not record (a tracer that could not see,
/// an untracked read) is reported as a refusal and not recorded.
pub fn run_planned(ctx: &Context, db: &Db, cases: &[TestCase], started: Instant) -> Result<(Vec<Ran>, usize, Vec<String>), String> {
    let mut ran = Vec::new();
    let mut refusals = Vec::new();
    for (n, case) in cases.iter().enumerate() {
        if started.elapsed() + crate::run::TEST_DEADLINE > WALL {
            return Ok((ran, cases.len() - n, refusals));
        }
        let run = run_test(ctx, case)?;
        if let Some(why) = run.refused {
            refusals.push(why);
            continue;
        }
        let result_id = record(db, case, &run)?;
        ran.push(Ran { case: case.clone(), outcome: run.outcome, why: run.why, seconds: run.duration_ms as f64 / 1000.0, result_id, output: run.output });
    }
    Ok((ran, 0, refusals))
}

/// Records the run and its findings (slow, over-broad, error).
fn record(db: &Db, case: &TestCase, run: &TestRun) -> Result<String, String> {
    let key = registration_key(&run.rows);
    let saved = SavedRun {
        test: &case.id,
        key: &key,
        rows: &run.rows,
        duration_ms: run.duration_ms,
        platform: &platform(),
        outcome: &run.outcome,
        output: &run.output,
        caller: "cjin",
    };
    let id = save_run(db, &saved)?;
    let file = vec![case.file()];
    if run.duration_ms > 5000 {
        save_finding(db, "slow", &case.id, &file, &format!("{} took {} s; a test over 5 s is slow.", case.id, run.duration_ms / 1000))?;
    }
    let read = run.rows.iter().filter(|r| r.kind == WT).count();
    if read > 200 {
        save_finding(db, "over-broad", &case.id, &file, &format!("{} reads {read} worktree files.", case.id))?;
    }
    if run.outcome == "error" {
        save_finding(db, "error", &case.id, &file, &format!("{}: {}", case.id, run.why))?;
    }
    Ok(id)
}
