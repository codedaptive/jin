//! `cjin forget`: clearing an error or a dispute.

use crate::context::open_context;
use ccsrv_db::OpenMode;
use cjin_diff::diff_rows;
use cjin_store::*;
use cjin_store_db::open_store;

/// Marks forgotten the observations of each of the test's registrations that match the tree and whose result is an
/// error or a dispute, so the next `prove` decides afresh. A pass or a plain failure is never reopened: when the
/// test has no error or dispute to clear, nothing changes and the exit is 3. Needs `--because "<reason>"`, which is
/// recorded.
pub(crate) fn forget(args: &[String]) -> i32 {
    let test = args.iter().find(|a| !a.starts_with("--"));
    let because = args.iter().position(|a| a == "--because").and_then(|i| args.get(i + 1));
    let (Some(test), Some(because)) = (test, because) else {
        eprintln!("cjin: forget needs <test> --because \"<reason>\".");
        return 3;
    };
    let done = (|| -> Result<Result<usize, String>, String> {
        let ctx = open_context()?;
        let db = open_store(&ctx.state_folder, &ctx.repo.id, OpenMode::Write)?;
        let regs = db.all_registrations()?;
        let groups = db.all_groups()?;
        let observations = db.observations_of(&[test.clone()])?;
        let mut kept = Vec::new();
        let mut keys = Vec::new();
        for (key, rows) in regs.by_test.get(test).into_iter().flatten() {
            let rows = cjin_diff::expand_groups(rows, &groups);
            if !rows.is_empty() && !diff_rows(&rows, &|r| ctx.evaluator.current(r)).is_empty() {
                continue;
            }
            let seen: Vec<&Observation> = observations.get(&(test.clone(), key.clone())).into_iter().flatten().collect();
            match cjin_plan::answer_of(&seen).map(|a| a.outcome) {
                Some(outcome) if outcome == "error" || outcome == "disputed" => keys.push(key.clone()),
                Some(outcome) => kept.push(outcome),
                None => {}
            }
        }
        if keys.is_empty() {
            let held = if kept.is_empty() { "no result on this tree".to_string() } else { format!("a {}", kept.join(" and a ")) };
            return Ok(Err(format!("{test} has {held}. forget clears only an error or a dispute.")));
        }
        let count = db.forget_test(test, &keys)?;
        db.save_finding("forgotten", test, &[], because)?;
        Ok(Ok(count))
    })();
    match done {
        Ok(Ok(n)) => {
            println!("forgot {n} observations of {test}.");
            0
        }
        Ok(Err(refused)) => {
            eprintln!("cjin: {refused}");
            3
        }
        Err(e) => super::problem(Default::default(), &e, false, false),
    }
}
