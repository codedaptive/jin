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
use cjin_runner::RunFault;
use super::judge::judge;
use super::judged::Judged;
use cjin_store::{counted, CallKind, Counted, Observation};
use std::collections::HashSet;
use std::time::Instant;

pub(crate) fn forget(args: &[String]) -> i32 {
    let test = args.iter().find(|a| !a.starts_with("--"));
    let because = args.iter().position(|a| a == "--because").and_then(|i| args.get(i + 1));
    let (Some(test), Some(because)) = (test, because) else {
        return super::problem(
            Default::default(),
            &RunFault::Failed("4:forget needs <test> --because \"<reason>\".\n\
                tool fault: usage; slower path: cjin forget --help".into()),
            false,
            false,
            &|_| {},
        );
    };
    let mut feedback = Vec::new();
    let done = open_context(true).and_then(|ctx| {
        if ctx.repo.id.is_none() { return Ok((None, None)); }
        let states = Git.file_states(&ctx.repo.top).map_err(cjin_procedure::git_fault)?;
        forget_in(ctx, &states, test, because, &mut feedback)
    });
    match done {
        Ok((count, stop)) => {
            let mut text = format!("{}\n", super::forgot_line::forgot_line(test, count.unwrap_or(0)));
            text.extend(feedback.iter().map(|line| crate::finding_line::finding_line(line) + "\n"));
            let Some(e) = stop else {
                return crate::answer::answer(&text, 0);
            };
            let (exit, message) = crate::error_exit::error_exit(&e, false, false);
            if exit != 5 {
                return super::problem(Report { findings: feedback, ..Default::default() }, &e, false, false, &|_| {});
            }
            let lost = crate::SAVE_LOST.load(std::sync::atomic::Ordering::SeqCst);
            let told = super::error_told::error_told(e.message(), lost, cjin_runner::runs_ended(), &crate::stop_said::stop_said)
                .and_then(super::stop_ending::stop_ending)
                .map(|line| line + "\n")
                .unwrap_or_default();
            if !message.is_empty() {
                text.push_str(&message);
                text.push('\n');
            }
            crate::answer::answer(&(text + &told), 5)
        }
        Err(e) => super::problem(Report { findings: feedback, ..Default::default() }, &e, false, true, &|_| {}),
    }
}

fn forget_in(
    ctx: Context, states: &FileStates, test: &str, because: &str, feedback: &mut Vec<String>,
) -> Result<(Option<usize>, Option<RunFault>), RunFault> {
    let started = Instant::now();
    let clock = move || started.elapsed();
    let events = |_| cjin_rows::WatchedChanges::default();
    let call = StoreCall::new();
    let owned = [test.to_string()];
    with_store(&ctx, OpenMode::Write, &call, &mut |db| {
        let head = || Git.head(&ctx.repo.top).map_err(cjin_procedure::git_fault);
        let (result, lines) = with_call(db, Some(CallKind::Forget), &ctx.repo.top, head, || {
            let named = &owned[..];
            let regs = db.registrations_of(named)?;
            let join = |body: &mut dyn FnMut(&crate::runners::Runners<'_>) -> Result<(), RunFault>| {
                with_joined_runners(&ctx, db, &call, &events, None, &clock, false, None, crate::look_permit::look_permit(), |runners, _| body(runners))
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
            let Judged { pooled, held, mut unreadable } = judge(
                test, &regs, &observations, holding, |id| db.output_for(id), |id| db.observation_of(id),
            )?;
            let keyless = unreadable.remove("");
            for reasons in unreadable.into_values().chain(keyless) {
                call.record_unreadable(test, &reasons);
            }
            if let Some(outcome) = refused(test, pooled, |id| db.output_for(id))? {
                return Err(format!(
                    "4:{test} has a {outcome}. forget clears only an error or a dispute.\n\
                     tool fault: not-forgettable; slower path: prove after the change"
                ).into());
            }
            let mut keys = cjin_procedure::clearable_keys(
                test, &observations, regs.unreadable_inputs.get(test), &|id| db.output_for(id),
            )?;
            keys.extend(held.into_iter().filter(|key| !keys.contains(key)).collect::<Vec<_>>());
            if keys.is_empty() {
                return Ok((None, None));
            }
            ctx.evaluator.set_up()?;
            let count = db.forget_test(test, &keys, Some(because)).map_err(|e| {
                cjin_cases::ToolFault::store_not_ready().error(&format!(
                    "store not ready, nothing forgotten: {}",
                    crate::unusable_reason::unusable_reason(&e)
                ))
            })?;
            let mut said = Report::default();
            let pruned = join(&mut |runners| {
                with_prune_context(&ctx, Some(runners), |prune| {
                    crate::prune_ended::prune_ended(crate::prune_saved::prune_saved(prune, db, &call, &mut said))
                })
            });
            feedback.extend(said.findings);
            crate::removal_findings::removal_findings(feedback);
            match pruned {
                Err(e @ RunFault::Stopped(..)) => Ok((Some(count), Some(e))),
                other => other.map(|()| (Some(count), None)),
            }
        });
        feedback.extend(lines);
        result
    })
}

fn refused(
    test: &str,
    pooled: Vec<&Observation>,
    output: impl Fn(&str) -> Result<Option<String>, String>,
) -> Result<Option<String>, String> {
    let Counted::Kept { kept, .. } = counted(test, pooled, output)? else {
        return Ok(None);
    };
    Ok(cjin_procedure::answer_of(&kept)
        .map(|answer| answer.outcome)
        .filter(|outcome| matches!(outcome.as_str(), "pass" | "fail")))
}

#[cfg(test)]
#[path = "forget_tests.rs"]
mod tests;
