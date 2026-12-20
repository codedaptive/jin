#[derive(Debug, Clone)]
pub enum ListingError {
    Fatal(String),
    Pending { message: String, tracer_fault: bool, tests: Vec<String>, reads: Option<Vec<cjin_rows::Row>> },
}

mod from_string;
mod stopped;
