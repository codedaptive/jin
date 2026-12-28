use std::fmt;

pub(crate) struct Failure {
    pub outcome: String,
    pub holds: bool,
    pub result_id: Option<String>,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.outcome.as_str() {
            "unreadable" => f.write_str("result Jin cannot read"),
            outcome if self.holds => f.write_str(outcome),
            outcome => write!(f, "{outcome} not shown to hold"),
        }
    }
}
