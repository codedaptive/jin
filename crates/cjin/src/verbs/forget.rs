use crate::context::{open_context, Context};
use crate::store_call::StoreCall;
use crate::with_call::with_call;
use crate::with_joined_runners::with_joined_runners;
use crate::with_prune_context::with_prune_context;
use crate::with_store::with_store;
use ccsrv_db::OpenMode;
use cjin_repo::{FileStates, Repository};
use cjin_repo_git::Git;
use cjin_report::Report;
use cjin_store::{CallKind, Counted, Observation};
use std::collections::{HashMap, HashSet};
use std::time::Instant;

#[derive(Default)]
struct Judged<'a> {
    kept: Vec<&'a Observation>,
    held: Vec<String>,
    missing: Vec<String>,
}

fn judged<'a>(
    test: &str,
    observations: &'a HashMap<(String, String), Vec<Observation>>,
    holding: HashSet<String>,
    output: impl Fn(&str) -> Result<Option<String>, String>,
) -> Result<Judged<'a>, String> {
    let mut judged = Judged::default();
    for ((t, key), rows) in observations {
        if t != test {
            continue;
        }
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
    let mut feedback = Vec::new();
    let done = open_context(true).and_then(|ctx| {
        let states = Git.file_states(&ctx.repo.top).map_err(crate::git_fault::git_fault)?;
        forget_in(ctx, &states, test, because, &mut feedback)
    });
    match done {
        Ok(count) => {
            let mut text = format!("{}\n", super::forgot_line::forgot_line(test, count.unwrap_or(0)));
            text.extend(feedback.iter().map(|line| super::finding_line::finding_line(line) + "\n"));
            crate::answer::answer(&text, 0)
        }
        Err(e) => super::problem(Report { findings: feedback, ..Default::default() }, &e, false, false),
    }
}

fn forget_in(
    ctx: Context, states: &FileStates, test: &str, because: &str, feedback: &mut Vec<String>,
) -> Result<Option<usize>, String> {
    let started = Instant::now();
    let clock = move || started.elapsed();
    let events = |_| (Default::default(), false);
    let call = StoreCall::new();
    let owned = [test.to_string()];
    with_store(&ctx, OpenMode::Write, &call, &mut |db| {
        let head = || crate::head_commit::head_commit(&ctx.repo.top);
        let (result, unclosed) = with_call(db, Some(CallKind::Forget), &ctx.repo.top, head, |db| {
            let named = &owned[..];
            let mut regs = db.registrations_of(named)?;
            if regs.latest_key.get(test) == Some(&cjin_store::Newest::Unusable) {
                call.newest_missing(test, "its inputs cannot be read");
                regs.by_test.remove(test);
            }
            let join = |body: &mut dyn FnMut(&crate::runners::Runners<'_>) -> Result<(), String>| {
                with_joined_runners(&ctx, db, &call, &events, None, &clock, 1, false, None, |runners, _| body(runners))
            };
            let mut holding = HashSet::new();
            if regs.by_test.contains_key(test) {
                ctx.evaluator.set_up()?;
                join(&mut |runners| {
                    holding = cjin_procedure::holding_keys(
                        &ctx.config, &ctx.repo.top, &Git, states, &ctx.evaluator, runners, db, test,
                    )?.into_iter().collect();
                    Ok(())
                })?;
            }
            let observations = db.observations_of(named)?;
            let Judged { kept, held, missing } = judged(test, &observations, holding, |id| db.output_for(id))?;
            if !missing.is_empty() {
                call.results_unreadable(test, &missing);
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
            ctx.evaluator.set_up()?;
            let count = db.forget_test(test, &keys, Some(because)).map_err(|e| {
                crate::store_not_ready::store_not_ready(&format!(
                    "store not ready, nothing forgotten: {}",
                    crate::unusable_reason::unusable_reason(&e)
                ))
            })?;
            let mut said = Report::default();
            let pruned = join(&mut |runners| {
                with_prune_context(&ctx, Some(runners), |prune| crate::prune_saved::prune_saved(prune, db, &call, &mut said))
            });
            feedback.extend(said.findings);
            crate::removal_findings::removal_findings(feedback);
            pruned?;
            Ok(Some(count))
        });
        feedback.extend(unclosed);
        result
    })
}

#[cfg(test)]
#[path = "forget_tests.rs"]
mod tests;
