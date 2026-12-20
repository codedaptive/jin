mod early;
mod early_with_rows;
mod error_why;
mod read_failed;
mod refused;
mod slow_row;
mod split;
mod unscanned;

pub(super) use early::early;
pub(super) use early_with_rows::early_with_rows;
use error_why::error_why;
pub(super) use read_failed::read_failed;
pub(super) use refused::refused;
use slow_row::slow_row;
pub(super) use split::split;
pub(super) use unscanned::unscanned;
use std::collections::{BTreeMap, BTreeSet};

pub(super) type Reports = BTreeMap<String, (String, String, i64, BTreeSet<String>)>;
