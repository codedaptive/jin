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

/// Counts batches in plan order using the same time and size limits that govern execution.
pub(super) fn batches(plan: &cjin_plan::Plan, json: bool) -> cjin_report::Batches {
    use cjin_limits::{fitting, MAX_ESTIMATE_MS, MAX_TESTS};
    use cjin_report::finish::{changed_files, file_counts};
    let tests = plan.to_run.len();
    let mut estimates = plan.estimate_ms.as_slice();
    let minutes = estimates.iter().sum::<i64>() as f64 / 60000.0;
    let mut count = 0;
    while !estimates.is_empty() {
        estimates = &estimates[fitting(estimates).max(1)..];
        count += 1;
    }
    let files = file_counts(&plan.to_run);
    if !json {
        println!(
            "This change needs {tests} tests, about {minutes:.1} min, in {count} batches of at most {MAX_TESTS} tests and {} min: {}.",
            MAX_ESTIMATE_MS / 60000,
            changed_files(&files)
        );
    }
    cjin_report::Batches { tests, minutes, count, files }
}
