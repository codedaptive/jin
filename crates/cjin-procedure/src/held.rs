use cjin_rows::Row;
use cjin_store::HeldTest;
use std::collections::BTreeSet;

pub(crate) struct Held {
    pub untold: BTreeSet<String>,
    pub ignored: BTreeSet<String>,
    pub dropped: BTreeSet<String>,
    pub results: Vec<HeldTest>,
    pub whole: BTreeSet<String>,
    pub rows: Vec<Row>,
    pub children: Vec<String>,
    pub full: bool,
    pub left_out: usize,
}
