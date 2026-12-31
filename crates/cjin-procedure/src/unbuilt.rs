use crate::builds_from_once::BuildsFromOnce;
use crate::scope::{within, Changed, Scope};
use crate::World;
use cjin_cases::TestCase;
use cjin_rows::{Row, LIST};
use std::collections::BTreeSet;

pub(crate) fn unbuilt(world: &World, once: &BuildsFromOnce, scope: &Scope, changed: &Changed, case: &TestCase, row: &Row, observed: &[Row]) -> bool {
    if row.kind != LIST || observed.contains(row) {
        return false;
    }
    if world.config.runner(&case.runner).is_none() {
        return false;
    }
    let below: BTreeSet<&String> = changed.files.iter().chain(&scope.moved)
        .filter(|file| row.name == "." || within(std::slice::from_ref(&row.name), file)).collect();
    !below.is_empty() && below.iter().all(|file| once.ask(case, file) == Some(false))
}
