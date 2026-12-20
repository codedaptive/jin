use crate::context::open_context;
use crate::store_call::StoreCall;
use crate::with_store::with_store;
use ccsrv_db::OpenMode;
use cjin_repo::Repository;
use cjin_repo_git::Git;
use cjin_store::{groups_for, Counted, Observation, Observed};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
struct Judged<'a> {
    kept: Vec<&'a Observation>,
    held: Vec<String>,
    missing: Vec<String>,
    unread: Vec<String>,
}

fn judged<'a>(
    test: &str,
    observations: &'a HashMap<(String, String), Observed>,
    holding: HashSet<String>,
    output: impl Fn(&str) -> Result<Option<String>, String>,
) -> Result<Judged<'a>, String> {
    let mut judged = Judged::default();
    for ((t, key), observed) in observations {
        if t != test {
            continue;
        }
        let rows = match observed {
            Observed::Read(rows) => rows,
            Observed::Missing(reason) => {
                judged.unread.push(reason.clone());
                continue;
            }
        };
        match cjin_store::counted(rows, &output)? {
            Counted::Missing(id) => judged.missing.push(id),
            Counted::Kept(results) if !results.is_empty() && holding.contains(key) => {
                judged.kept.extend(results);
                judged.held.push(key.clone());
            }
            Counted::Kept(_) => {}
        }
    }
    Ok(judged)
}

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
            let Judged { kept, held, missing, unread } = judged(
                test,
                &observations,
                cjin_procedure::holding_keys(&ctx.config, &states, &ctx.evaluator, test, &regs, &groups)
                    .into_iter().collect(),
                |id| db.output_for(id),
            )?;
            if !missing.is_empty() {
                call.results_unreadable(test, &missing);
            }
            if let Some(reason) = unread.iter().min() {
                call.record_unreadable(test, reason);
            }
            if let Some(held @ ("pass" | "fail")) = cjin_procedure::answer_of(&kept).map(|a| a.outcome).as_deref() {
                return Err(format!(
                    "4:{test} has a {held}. forget clears only an error or a dispute.\n\
                     tool fault: not-forgettable; slower path: prove after the change"
                ));
            }
            let mut keys = cjin_procedure::clearable_keys(test, &observations, &|id| db.output_for(id))?;
            keys.extend(held.into_iter().filter(|key| !keys.contains(key)).collect::<Vec<_>>());
            if keys.is_empty() {
                return Ok(None);
            }
            let count = db.forget_test(test, &keys)?;
            call.or_missing(|| db.save_finding("forgotten", test, &[], because))?;
            Ok(Some(count))
        })
    })();
    match done {
        Ok(None) => crate::answer::answer(&format!("{test} has no result on this tree; nothing to forget.\n"), 0),
        Ok(Some(n)) => crate::answer::answer(&format!("forgot {n} observations of {test}.\n"), 0),
        Err(e) => super::problem(Default::default(), &e, false, false),
    }
}

#[cfg(test)]
#[path = "forget_tests.rs"]
mod tests;
