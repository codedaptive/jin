use crate::{StopKind, TestRun};
use cjin_rows::{Reason, Row};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunError {
    Fatal(String),
    Unknown { message: String, reason: Reason },
    Gone { message: String },
    FileNotFound { file: String, message: String },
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
    Unfinished { message: String, kept: Vec<Option<TestRun>>, fault: Option<crate::MetFault> },
    Bounded { message: String, stop: StopKind, kept: Vec<Option<TestRun>>, fault: Option<crate::MetFault> },
    NeverStarted { message: String, stop: StopKind, fault: Option<crate::MetFault> },
}

mod file_not_found;
mod from_run_fault;
mod from_string;
mod gone;
mod no_result;
mod unfinished;
mod unknown;
