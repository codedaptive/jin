use crate::TestRun;
use cjin_rows::Row;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunError {
    Fatal(String),
    LeftOut(String),
    Learned(Vec<String>),
    Pending {
        message: String,
        fault: Option<String>,
        tracer_fault: bool,
        tree_changed: bool,
        retry_on_change: Option<Vec<Row>>,
        reads: Vec<Row>,
    },
    Partial(Vec<Option<TestRun>>),
    Bounded { message: String, kept: Vec<Option<TestRun>> },
}

mod from_string;
mod unknown;
