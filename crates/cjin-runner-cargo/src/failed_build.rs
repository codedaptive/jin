use cjin_rows::RowSource;
use cjin_runner::ListingError;
use cjin_tracer::Traced;
use std::collections::BTreeSet;
use std::time::SystemTime;

pub(super) fn failed_build(evaluator: &dyn RowSource, tracked: &BTreeSet<String>, trace: &Traced, started: SystemTime) -> ListingError {
    let tail: Vec<_> = trace.output.lines().filter(|l| !l.starts_with("{\"reason\":\"compiler-artifact\"")).rev().take(10).collect();
    let message = format!("Cargo build failed {}: {}", trace.why, tail.join("\n"));
    let read = evaluator.rows_from_reads(&trace.reads, &trace.kinds, tracked, &trace.created);
    if let Some(path) = read.untracked.first() {
        return ListingError::Fatal(format!("{message}\n{}", cjin_execution::untracked_read("the Cargo build", path)));
    }
    if let Some(file) = evaluator.changed_since(&read.rows, started) {
        return ListingError::Fatal(format!("{message}\n{file} changed during the Cargo build"));
    }
    ListingError::Failed { message, reads: if trace.over_limit { vec![] } else { read.rows } }
}
