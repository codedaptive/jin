use cjin_rows::RowSource;
use cjin_runner::ListingError;
use cjin_tracer::Traced;
use std::collections::BTreeSet;

pub(super) fn failed_build(evaluator: &dyn RowSource, visible: &BTreeSet<String>, trace: &Traced) -> ListingError {
    let tail: Vec<_> = trace.output.lines().filter(|l| !l.starts_with("{\"reason\":\"compiler-artifact\"")).rev().take(10).collect();
    let read = evaluator.rows_from_reads(&trace.reads, &trace.kinds, visible, &trace.created);
    ListingError::Failed {
        message: format!("Cargo build failed {}: {}", trace.why, tail.join("\n")),
        reads: if read.untracked.is_empty() && !trace.over_limit { read.rows } else { vec![] },
    }
}
