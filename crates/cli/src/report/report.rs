use super::{CheckReport, Problem};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Report {
    pub verb: &'static str,
    pub checks: Vec<CheckReport>,
    pub notes: Vec<String>,
    pub problems: Vec<Problem>,
    pub partial: bool,
    pub commit: Option<String>,
    pub asked: Vec<String>,
}
