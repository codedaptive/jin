use cjin_runner::RunError;

pub struct Refused {
    pub error: RunError,
    pub inputs: Vec<cjin_rows::Row>,
}
