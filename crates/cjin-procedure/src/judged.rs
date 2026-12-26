use cjin_cases::TestCase;
use cjin_report::Answer;
use cjin_rows::Row;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(crate) struct Judged {
    pub unread: Vec<crate::unread::Unread>,
    pub dropped: BTreeSet<String>,
    pub not_shown: Vec<(String, String)>,
    pub answered: Vec<(TestCase, Answer)>,
    pub spared: Vec<(TestCase, Answer)>,
    pub to_run: Vec<(TestCase, Vec<String>)>,
    pub estimates: Vec<Option<i64>>,
    pub rows: Vec<(String, Vec<Row>)>,
    pub candidates: BTreeSet<String>,
    pub claims: BTreeMap<String, Vec<Row>>,
    pub foreign: Vec<String>,
    pub left_out: Vec<(TestCase, String)>,
    pub retired: Vec<String>,
}
