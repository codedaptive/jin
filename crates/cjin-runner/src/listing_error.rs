#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListingError {
    Fatal(String),
    Pending { message: String, tracer_fault: bool, tests: Vec<String>, fault: Option<crate::MetFault> },
}

mod from_string;
