use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Built {
    pub module: String,
    pub files: BTreeMap<String, String>,
}
