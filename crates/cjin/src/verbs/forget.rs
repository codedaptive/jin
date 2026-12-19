use crate::context::open_context;
use crate::store_call::StoreCall;
use crate::with_store::with_store;
use ccsrv_db::OpenMode;
use cjin_diff::diff_rows;
use cjin_repo::Repository;
use cjin_repo_git::Git;
use cjin_rows::Row;
use cjin_store::{groups_for, Observation, Observations};

pub(crate) fn forget(args: &[String]) -> i32 {
    let test = args.iter().find(|a| !a.starts_with("--"));
    let because = args.iter().position(|a| a == "--because").and_then(|i| args.get(i + 1));
    let (Some(test), Some(because)) = (test, because) else {
        return super::problem(
            Default::default(),
            "4:forget needs <test> --because \"<reason>\".\n\
             tool fault: usage; slower path: cjin forget --help",
            false,
            false,
        );
    };
    let done = (|| -> Result<Option<usize>, String> {
        let ctx = open_context(true)?;
        let states = Git.file_states(&ctx.repo.top).map_err(crate::git_fault::git_fault)?;
        let call = StoreCall::new();
        with_store(&ctx, OpenMode::Write, &call, &mut |db| {
            let named = std::slice::from_ref(test);
            let mut regs = db.registrations_of(named)?;
            if regs.latest_key.get(test) == Some(&cjin_store::Newest::Unusable) {
                call.newest_missing(test, "its inputs cannot be read");
                regs.by_test.remove(test);
            }
            let groups = groups_for(db, regs.by_test.get(test).into_iter().flatten().flat_map(|(_, rows)| rows))?;
            let observations = db.observations_of(named)?;
            let mut keys = Vec::new();
            let mut seen = Vec::new();
            let claimed = |row: &Row| cjin_procedure::claimed_now(&states, &ctx.evaluator, &ctx.config.zones, row);
            let now = |row: &Row| cjin_procedure::row_now(&states, &ctx.evaluator, row);
            let newest = match regs.latest_key.get(test) { Some(cjin_store::Newest::Usable(key)) => regs.by_test.get(test).and_then(|rows| rows.get(key)), _ => None };
            let accumulated: Vec<Row> = newest.map(|rows| cjin_diff::expand_groups(rows, &groups)).unwrap_or_default().into_iter()
                .filter(is_claim).filter_map(|row| Some(Row::new(&row.kind, &row.name, claimed(&row)?))).collect();
            for (key, rows) in regs.by_test.get(test).into_iter().flatten() {
                if key_holds(cjin_diff::expand_groups(rows, &groups), &accumulated, &claimed, &now) {
                    let found = observations.get(&(test.clone(), key.clone())).into_iter().flatten();
                    if let Some(id) = collect_key(db, key, found, &mut seen, &mut keys)? {
                        call.newest_missing(test, &format!("the output of its result {id} cannot be read"));
                        return Ok(None);
                    }
                }
            }
            let outcome = cjin_procedure::answer_of(&seen).map(|answer| answer.outcome);
            match outcome.as_deref() {
                Some("error" | "disputed") => {}
                Some(held) => return Err(format!(
                    "4:{test} has a {held}. forget clears only an error or a dispute.\n\
                     tool fault: not-forgettable; slower path: prove after the change"
                )),
                None => return Ok(None),
            }
            let count = db.forget_test(test, &keys)?;
            call.or_missing(|| db.save_finding("forgotten", test, &[], because))?;
            Ok(Some(count))
        })
    })();
    match done {
        Ok(None) => {
            println!("{test} has no result on this tree; nothing to forget.");
            0
        }
        Ok(Some(n)) => {
            println!("forgot {n} observations of {test}.");
            0
        }
        Err(e) => super::problem(Default::default(), &e, false, false),
    }
}

fn is_claim(row: &Row) -> bool {
    row.kind == cjin_rows::NODE || row.kind == cjin_rows::CLAIM
}

fn key_holds(
    rows: Vec<Row>,
    accumulated: &[Row],
    claimed: &dyn Fn(&Row) -> Option<String>,
    now: &dyn Fn(&Row) -> String,
) -> bool {
    if !accumulated.iter().all(|claim| cjin_procedure::recorded(&rows, claim)) {
        return false;
    }
    let (claims, rows): (Vec<_>, Vec<_>) = rows.into_iter().partition(is_claim);
    if claims.iter().any(|row| claimed(row).as_deref() != Some(row.hash.as_str())) {
        return false;
    }
    rows.is_empty() || diff_rows(&rows, now).is_empty()
}

fn collect_key<'a>(
    db: &(impl Observations + ?Sized),
    key: &str,
    found: impl Iterator<Item = &'a Observation>,
    seen: &mut Vec<&'a Observation>,
    keys: &mut Vec<String>,
) -> Result<Option<String>, String> {
    match cjin_store::counted(found, |id| db.output_for(id))? {
        cjin_store::Counted::Kept(kept) => {
            if !kept.is_empty() {
                keys.push(key.to_owned());
            }
            seen.extend(kept);
            Ok(None)
        }
        cjin_store::Counted::Missing(id) => Ok(Some(id)),
    }
}
