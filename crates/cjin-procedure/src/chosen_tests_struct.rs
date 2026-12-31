use cjin_cases::TestCase;
use std::collections::BTreeSet;

pub(crate) struct ChosenTests {
    pub listed: BTreeSet<String>,
    pub elsewhere: BTreeSet<String>,
    pub cases: Vec<(TestCase, Vec<String>)>,
    pub doubtful: Vec<(TestCase, Vec<String>)>,
}
