use cjin_rows::Row;

#[derive(Debug, Clone)]
pub enum ListingError {
    Fatal(String),
    Pending { message: String, tracer_fault: bool, tests: Vec<String> },
    Failed { message: String, reads: Vec<Row> },
}

mod changed;
mod from_string;
mod stopped;
