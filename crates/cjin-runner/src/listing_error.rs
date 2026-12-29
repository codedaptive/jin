#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListingError {
    Fatal(String),
    Failed {
        message: String,
        reads: Vec<cjin_rows::Row>,
    },
    Pending {
        message: String,
        tracer_reason: Option<String>,
        tests: Vec<String>,
        stop: Option<crate::StopKind>,
        fault: Option<crate::MetFault>,
        changed: Option<String>,
    },
}

mod from_run_fault;
mod from_string;
