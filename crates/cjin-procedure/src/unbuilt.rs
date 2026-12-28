use crate::builds_from_once::BuildsFromOnce;
use crate::scope::{within, Changed, Scope};
use cjin_cases::TestCase;
use cjin_rows::{never_equal, Row, LIST};
use std::collections::BTreeSet;

pub(crate) fn unbuilt(once: &BuildsFromOnce, scope: &Scope, changed: &Changed, case: &TestCase, row: &Row, observed: &[Row]) -> bool {
    if row.kind != LIST || never_equal(&row.hash) || observed.contains(row) {
        return false;
    }
    let below: BTreeSet<&String> = changed.files.iter().chain(&scope.moved)
        .filter(|file| row.name == "." || within(std::slice::from_ref(&row.name), file)).collect();
    !below.is_empty() && below.iter().all(|file| once.ask(case, file) == Some(false))
}
