mod early;
mod early_with_rows;
mod read_failed;
mod split;
#[cfg(test)]
mod split_tests;
mod unscanned;

pub(super) use early::early;
pub(super) use early_with_rows::early_with_rows;
pub(super) use read_failed::read_failed;
pub(super) use split::split;
pub(super) use unscanned::unscanned;
use std::collections::{BTreeMap, BTreeSet};

pub(super) type Reports = BTreeMap<String, (String, String, i64, BTreeSet<String>)>;
