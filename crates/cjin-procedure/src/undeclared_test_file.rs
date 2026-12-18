use crate::Known;
use std::collections::BTreeMap;

pub fn undeclared_test_file<V>(file: &str, declared: &BTreeMap<String, V>, listed: Known) -> bool {
    !declared.contains_key(file) && listed == Known::Refused
}
