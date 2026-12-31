use cjin_runner::RunError;

pub struct Refused {
    pub output: String,
    pub changed: Vec<String>,
    pub error: RunError,
    pub inputs: Vec<cjin_rows::Row>,
}
