//! Check whether another batch still owns its claim.
use cjin_report::Report;
use cjin_store::{History, Invocation};

pub(super) fn alive(pid: i64) -> bool {
    std::process::Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Records the counts and duration of the completed invocation.
pub(super) fn save_invocation(
    db: &dyn History,
    args: &super::ProveArgs,
    report: &Report,
    refused: usize,
    started: std::time::Instant,
) -> Result<(), String> {
    let kind = if args.record {
        "record"
    } else if args.tool_changed {
        "tool-changed"
    } else {
        "prove"
    };
    let call = Invocation {
        caller: "cjin",
        kind,
        reason: args.because.as_deref().unwrap_or(""),
        picked: report.inventory as i64,
        answered: report.answered.len() as i64,
        ran: report.ran.len() as i64,
        refused: refused as i64,
        seconds: started.elapsed().as_secs() as i64,
    };
    db.save_invocation(&call)
}

/// Only consecutive attempts at the same test with the same diagnosis warrant an owner finding.
pub(super) fn repeats(db: &dyn History, faults: &cjin_store::Faults, report: &mut Report) -> Result<(), String> {
    if report.ran.is_empty() && faults.is_empty() {
        return Ok(());
    }
    let completed: Vec<_> = report.ran.iter().map(|r| r.case.id.as_str()).collect();
    let previous = db.update_faults(&completed, faults)?;
    let mut messages = Vec::new();
    for (test, message) in faults {
        if previous.get(test) == Some(message) {
            let finding = format!("Owner action needed after two consecutive attempts. {message}");
            messages.push(cjin_store::Finding::Feedback {
                kind: cjin_store::REPEATED_FAULT, tests: std::slice::from_ref(test), message: finding.clone(),
            });
            report.findings.push(finding);
        }
    }
    db.save_findings(&messages)
}

/// Announce a multi-batch selection once, in the requested format.
pub(super) fn announce(args: &super::ProveArgs, report: &mut Report, continuing: impl FnOnce() -> Result<bool, String>,
    planned: &cjin_plan::Plan, batched: bool) -> Result<(), String> {
    use cjin_limits::{batch_message, batch_totals};
    use cjin_report::finish::{changed_files, file_counts};
    let announce = !args.is_batch()
        && !planned.to_run.is_empty()
        && (!planned.environment_only || args.plan)
        && (batched || continuing().map_err(|e| format!("4:{e}"))?);
    if args.json && (announce || (args.is_batch() && batched)) {
        let (minutes, count) = batch_totals(&planned.estimate_ms);
        report.batches = Some(cjin_report::Batches { tests: planned.to_run.len(), minutes, count, files: file_counts(&planned.to_run) });
    } else if !args.json && announce {
        let changed = changed_files(&file_counts(&planned.to_run));
        if let Some(message) = batch_message(&planned.estimate_ms, &changed) {
            println!("{message}");
        }
    }
    Ok(())
}
