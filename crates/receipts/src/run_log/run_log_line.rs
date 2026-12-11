use crate::receipt::{receipt_times, verdict_label, Receipt, TimeAnswer};

use super::rfc3339_utc;

pub(crate) fn run_log_line(receipt: &Receipt, not_counted: bool, ccjin: &str) -> String {
    let tests = if not_counted {
        "tests=uncounted".to_owned()
    } else {
        format!("passed={} failed={} skipped={}", receipt.tests.passed, receipt.tests.failed, receipt.tests.skipped)
    };
    let times = receipt_times(receipt);
    let code: String = receipt.code.before.chars().take(16).collect();
    let commit = receipt.code.commit.as_deref().unwrap_or("-");
    let edits = if receipt.code.clean == Some(false) { " +edits" } else { "" };
    format!(
        "{} {} {} {tests} wall={} cpu={} code={code} commit={commit}{edits} ccjin={ccjin} receipt={}",
        rfc3339_utc(receipt.time.started_ms),
        receipt.platform,
        verdict_label(receipt.outcome.verdict).replace(' ', "-"),
        seconds(times.wall),
        seconds(times.cpu),
        receipt.id,
    )
}

fn seconds(answer: TimeAnswer) -> String {
    match answer {
        TimeAnswer::Measured(seconds) => format!("{seconds:.3}"),
        _ => "-".to_owned(),
    }
}
