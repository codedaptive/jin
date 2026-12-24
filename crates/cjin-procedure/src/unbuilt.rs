use crate::scope::{within, Changed, Scope};
use crate::World;
use cjin_cases::TestCase;
use cjin_rows::{never_equal, Row, LIST};
use std::collections::BTreeSet;

pub(crate) fn unbuilt(world: &World, scope: &Scope, changed: &Changed, case: &TestCase, row: &Row, observed: &[Row]) -> bool {
    if row.kind != LIST || never_equal(&row.hash) || observed.contains(row) {
        return false;
    }
    let Some(runner) = world.config.runner(&case.runner) else { return false };
    let below: BTreeSet<&String> = changed.files.iter().chain(&scope.moved)
        .filter(|file| row.name == "." || within(std::slice::from_ref(&row.name), file)).collect();
    !below.is_empty() && below.iter().all(|file| world.runners.runner(&runner.kind).builds_from(case, file) == Some(false))
}
