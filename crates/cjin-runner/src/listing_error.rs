/// A refused source may name tests for diagnostics, never for proof.
#[derive(Debug, Clone)]
pub enum ListingError {
    Fatal(String),
    Pending { message: String, tracer_fault: bool, tests: Vec<String> },
}

mod from_string;
