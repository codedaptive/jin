use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holder {
    pub folder: PathBuf,
    pub commit: Option<String>,
    pub results: Vec<String>,
    pub receipts: Vec<String>,
    pub listings: Vec<(String, String)>,
}
