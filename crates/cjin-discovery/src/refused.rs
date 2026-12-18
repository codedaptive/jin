use cjin_cases::TestCase;

#[derive(Default, Debug)]
pub struct Refused {
    pub failed: Vec<String>,
    pub pending: Vec<(TestCase, Vec<String>)>,
    pub messages: Vec<String>,
    pub findings: Vec<String>,
    pub untracked: Vec<String>,
    pub tracer_fault: bool,
    pub fatal: Option<String>,
    pub visited: Vec<String>,
}
