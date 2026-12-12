use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{CodeSize, OutsideEntry};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CodePart {
    pub before: String,
    pub after: String,
    pub cover: String,
    pub paths: Vec<String>,
    #[serde(default, skip_serializing)]
    pub files: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<CodeSize>,
    pub commit: Option<String>,
    pub clean: Option<bool>,
    pub sealed: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outside: Vec<OutsideEntry>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub caller_env: BTreeMap<String, Option<String>>,
}
