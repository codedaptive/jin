//! `cjin forget`: clearing an error or a dispute.

use crate::context::open_context;
use ccsrv_db::OpenMode;
use cjin_diff::diff_rows;
use cjin_repo::Repository;
use cjin_repo_git::Git;
use cjin_rows::RowSource;
use cjin_store::*;
use cjin_store_db::open_store;

/// Judges the observations of all of the test's registrations that match the tree together, reading only that test's
/// history: a registration matches when every row it read holds now, every file Ting claimed reaches the test is at
/// the content it recorded, and every zone it recorded is at the code it recorded, so results of different code are
/// never combined; when together they are an error or a dispute, marks them forgotten so the next `prove` decides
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
        for (key, rows) in regs.by_test.get(test).into_iter().flatten() {
            let rows = cjin_diff::expand_groups(rows, &groups);
            let (claims, rows): (Vec<_>, Vec<_>) = rows.into_iter().partition(|row| row.kind == cjin_rows::NODE || row.kind == cjin_rows::CLAIM);
            let claimed = |row: &cjin_rows::Row| cjin_procedure::claimed_now(&states, &ctx.evaluator, &ctx.config.zones, row);
            if claims.iter().any(|row| claimed(row).as_deref() != Some(row.hash.as_str())) {
                continue;
            }
            if !rows.is_empty() && !diff_rows(&rows, &|r| ctx.evaluator.current(r)).is_empty() {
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
