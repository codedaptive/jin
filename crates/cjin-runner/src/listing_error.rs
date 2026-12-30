#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListingError {
    Fatal(String),
    FatalTool(crate::MetFault),
    Failed {
        message: String,
        reads: Vec<cjin_rows::Row>,
    },
    Pending {
        message: String,
        tracer_reason: Option<String>,
        tests: Vec<String>,
        stop: Option<crate::StopKind>,
        faults: Vec<crate::MetFault>,
        unkept: Option<crate::Unkept>,
    },
}

mod from_run_fault;
mod from_string;
