use cjin_runner::{RunError, TestRun};

pub struct Refused {
    pub error: RunError,
    pub inputs: Vec<cjin_rows::Row>,
    pub launched: Option<TestRun>,
}
