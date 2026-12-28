use super::Execution;
use cjin_rows::{DIRECTORY, STAT};
use std::collections::BTreeSet;

pub(super) fn directory(ctx: &Execution<'_>, parents: &BTreeSet<String>, name: &str) -> bool {
    parents.contains(name) && !ctx.tracked.contains(name) && ctx.evaluator.now(STAT, name).hash == DIRECTORY
}
