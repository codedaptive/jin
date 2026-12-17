//! `cjin forget`: clearing an error or a dispute.

use crate::context::open_context;
use ccsrv_db::OpenMode;
use cjin_diff::diff_rows;
use cjin_repo::Repository;
use cjin_repo_git::Git;
use cjin_store::*;
use cjin_store_db::open_store;

/// Judges the observations of all of the test's registrations that match the tree together, reading only that test's
/// history: a registration matches when it recorded every claim its newest registration carries (each file Ting
/// claimed reaches the test, at its content now, and each zone, at its code now), every claim of its own holds now,
/// and every row it read holds now (`row_now`: a file a sparse checkout leaves out is its index entry), so results of
/// different code are never combined, and an older pass that never saw a file cannot dispute a failure that did; when together they are an error or a dispute, marks them forgotten so the next `prove` decides
/// afresh. A pass or a plain failure is never reopened: nothing changes and the exit is 3. Needs
/// `--because "<reason>"`, which is recorded.
pub(crate) fn forget(args: &[String]) -> i32 {
    let test = args.iter().find(|a| !a.starts_with("--"));
    let because = args.iter().position(|a| a == "--because").and_then(|i| args.get(i + 1));
    let (Some(test), Some(because)) = (test, because) else {
        eprintln!("cjin: forget needs <test> --because \"<reason>\".");
        return 3;
    };
    let done = (|| -> Result<Result<usize, String>, String> {
        let ctx = open_context(true)?;
        let db = open_store(&ctx.state_folder, &ctx.repo.id, OpenMode::Write)?;
        let named = std::slice::from_ref(test);
        let regs = db.registrations_of(named)?;
        let groups = groups_for(&db, regs.by_test.get(test).into_iter().flatten().flat_map(|(_, rows)| rows))?;
        let observations = db.observations_of(named)?;
        let mut keys = Vec::new();
        let mut seen = Vec::new();
        let states = Git.file_states(&ctx.repo.top).map_err(|e| format!("4:{e}"))?;
        let claimed = |row: &cjin_rows::Row| cjin_procedure::claimed_now(&states, &ctx.evaluator, &ctx.config.zones, row);
        let is_claim = |row: &cjin_rows::Row| row.kind == cjin_rows::NODE || row.kind == cjin_rows::CLAIM;
        let newest = regs.latest_key.get(test).and_then(|key| regs.by_test.get(test)?.get(key));
        let accumulated: Vec<cjin_rows::Row> = newest.map(|rows| cjin_diff::expand_groups(rows, &groups)).unwrap_or_default().into_iter()
            .filter(is_claim).filter_map(|row| Some(cjin_rows::Row::new(&row.kind, &row.name, claimed(&row)?))).collect();
        for (key, rows) in regs.by_test.get(test).into_iter().flatten() {
            let rows = cjin_diff::expand_groups(rows, &groups);
            if !accumulated.iter().all(|claim| cjin_procedure::recorded(&rows, claim)) {
                continue;
            }
            let (claims, rows): (Vec<_>, Vec<_>) = rows.into_iter().partition(is_claim);
            if claims.iter().any(|row| claimed(row).as_deref() != Some(row.hash.as_str())) {
                continue;
            }
            if !rows.is_empty() && !diff_rows(&rows, &|r| cjin_procedure::row_now(&states, &ctx.evaluator, r)).is_empty() {
                continue;
            }
            let found = observations.get(&(test.clone(), key.clone())).into_iter().flatten();
            let before = seen.len();
            seen.extend(found);
            if seen.len() > before {
                keys.push(key.clone());
            }
        }
        let outcome = cjin_procedure::answer_of(&seen).map(|answer| answer.outcome);
        match outcome.as_deref() {
            Some("error" | "disputed") => {}
            Some(held) => return Ok(Err(format!("{test} has a {held}. forget clears only an error or a dispute."))),
            None => return Ok(Err(format!("{test} has no result on this tree. forget clears only an error or a dispute."))),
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
