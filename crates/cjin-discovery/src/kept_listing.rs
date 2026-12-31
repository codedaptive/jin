use cjin_cases::FileRoles;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptListing {
    pub source: String,
    pub code: String,
    pub why: String,
    pub roles: Option<FileRoles>,
    pub free: Option<String>,
    pub key: Option<String>,
}
