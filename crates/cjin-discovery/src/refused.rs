use cjin_cases::TestCase;

#[derive(Default, Debug)]
pub struct Refused {
    pub failed: Vec<String>,
    pub faulted: Vec<(String, String)>,
    pub pending: Vec<(TestCase, Vec<String>)>,
    pub messages: Vec<String>,
    pub findings: Vec<String>,
    pub untracked: Vec<String>,
    pub fatal: Option<String>,
    pub store: Option<String>,
    pub visited: Vec<String>,
}
