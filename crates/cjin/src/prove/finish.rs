//! What a proof leaves behind: its invocation row, repeated faults, and the batch announcement.
use cjin_report::Report;
use cjin_store::{History, Invocation};

/// Records the counts and duration of the completed invocation.
pub(super) fn save_invocation(
    db: &dyn History,
    report: &Report,
    refused: usize,
    started: std::time::Instant,
) -> Result<(), String> {
    let call = Invocation {
        caller: "cjin",
        kind: "prove",
        reason: "",
        picked: report.inventory as i64,
        answered: report.answered.len() as i64,
        ran: report.ran.len() as i64,
        refused: refused as i64,
        seconds: started.elapsed().as_secs() as i64,
    };
    db.save_invocation(&call)
}

/// Two consecutive attempts at the same test with the same diagnosis are a repeated-fault finding.
pub(super) fn repeats(db: &dyn History, faults: &cjin_store::Faults, report: &mut Report) -> Result<(), String> {
    if report.ran.is_empty() && faults.is_empty() {
        return Ok(());
    }
    let completed: Vec<_> = report.ran.iter().map(|r| r.case.id.as_str()).collect();
    let previous = db.update_faults(&completed, faults)?;
    let mut messages = Vec::new();
    for (test, message) in faults {
        if previous.get(test) == Some(message) {
            let finding = format!("{test} gave the same fault on two consecutive attempts. {message}");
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
    let announce = !planned.to_run.is_empty() && (batched || continuing().map_err(|e| format!("4:{e}"))?);
    if args.json && announce {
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
