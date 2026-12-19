use super::Execution;
use cjin_rows::{Row, LIST};

pub(super) fn snapshot(ctx: &Execution<'_>, inputs: &[Row]) -> Vec<Row> {
    let mut rows: Vec<_> = inputs.iter().map(|r| {
        if r.kind == LIST { r.clone() } else { ctx.evaluator.now(&r.kind, &r.name) }
    }).collect();
    rows.sort();
    rows.dedup();
    rows
}
