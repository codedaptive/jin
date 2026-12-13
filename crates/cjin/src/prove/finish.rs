//! Final verification and batch diagnostics.
use cjin_plan::plan;
use cjin_report::Report;
use cjin_store::Store;
/// Before success, matches every test it answered or ran again, reading the tree afresh and the outcomes in a
/// fresh read: a file edited during the `prove` refuses it, and a failure or dispute another process recorded
/// meanwhile under a matching registration is seen.
pub(super) fn recheck_answers(ctx: &cjin_execution::Context, db: &dyn Store, report: &mut Report) -> Result<(), String> {
    ctx.evaluator.forget();
    let answered: Vec<_> = report.answered.iter().map(|(c, _)| c.clone()).collect();
    let ran: Vec<_> = report.ran.iter().map(|r| r.case.clone()).collect();
    let fresh = plan(&|row| ctx.evaluator.current(row), db, answered.iter().chain(ran.iter()).cloned().collect())?;
    if let Some((case, why)) = fresh.to_run.first() {
        return Err(format!(
            "{} changed while this prove ran ({} no longer matches). Prove again when nothing is editing the tree.",
            why.join(", "),
            case.id
        ));
    }
    let ids: std::collections::BTreeSet<&String> = answered.iter().map(|c| &c.id).collect();
    report.answered = fresh.answered.into_iter().filter(|(c, _)| ids.contains(&c.id)).collect();
    Ok(())
}

pub(super) fn exit_code(report: &Report, refusals: &[String]) -> i32 {
    // Work left comes first, so a failure in an early batch does not stop the batches; the last batch reports it.
    let bad = report.ran.iter().any(|r| r.outcome != "pass") || report.answered.iter().any(|(_, a)| a.outcome != "pass");
    if report.remaining > 0 && refusals.is_empty() {
        5
    } else if bad {
        1
    } else if !refusals.is_empty() {
        3
    } else {
        0
    }
}

/// Each changed file and how many planned tests read it, most first.
pub(super) fn changed_files(to_run: &[(cjin_cases::TestCase, Vec<String>)]) -> String {
    let mut counts: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for (_, why) in to_run {
        for file in why {
            *counts.entry(file).or_default() += 1;
        }
    }
    let mut list: Vec<_> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1));
    list.iter().take(10).map(|(f, n)| format!("{f} ({n})")).collect::<Vec<_>>().join(", ")
}

pub(super) fn alive(pid: i64) -> bool {
    std::process::Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}
