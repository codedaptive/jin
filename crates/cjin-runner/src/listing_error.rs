#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListingError {
    Fatal(String),
    Pending {
        message: String,
        tracer_fault: bool,
        tests: Vec<String>,
        stop: Option<crate::StopKind>,
        fault: Option<crate::MetFault>,
        changed: Option<String>,
    },
}

mod from_run_fault;
mod from_string;
