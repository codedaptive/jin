use crate::Execution;
use cjin_rows::{Row, LIST, WT};
use std::collections::BTreeSet;

pub(crate) fn widest_cover(ctx: &Execution<'_>) -> Vec<Row> {
    let mut dirs = BTreeSet::from([""]);
    let mut rows = Vec::new();
    for file in ctx.tracked {
        rows.push(ctx.evaluator.now(WT, file));
        dirs.extend(file.match_indices('/').map(|(end, _)| &file[..end]));
    }
    rows.extend(dirs.into_iter().map(|dir| ctx.evaluator.now(LIST, dir)));
    rows
}

#[cfg(test)]
#[path = "widest_cover_tests.rs"]
mod tests;
