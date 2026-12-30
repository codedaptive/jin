use crate::{StopKind, Unkept};
use cjin_rows::{Reason, Row};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ending {
    Fatal(String),
    Unknown { message: String, reason: Reason },
    Gone { message: String },
    FileNotFound { file: String, message: String },
    LeftOut(String, std::time::Instant),
    Learned(Vec<String>),
    Pending {
        message: String,
        fault: Option<String>,
        tracer_fault: bool,
        unkept: Option<Unkept>,
        retry_on_change: Option<Vec<Row>>,
        reads: Vec<Row>,
    },
    Partial,
    Unfinished { message: String },
    Bounded { message: String, stop: StopKind },
    NeverStarted { message: String, stop: StopKind },
    NotStarted { message: String },
}
