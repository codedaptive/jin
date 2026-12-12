use super::{CheckFileOutcome, GitattributesLine};

#[derive(Debug, Clone, PartialEq)]
pub struct InitOutcome {
    pub check_file: CheckFileOutcome,
    pub made_folder: bool,
    pub gitattributes: GitattributesLine,
    pub run_log_line: bool,
    pub ran_in: String,
}
