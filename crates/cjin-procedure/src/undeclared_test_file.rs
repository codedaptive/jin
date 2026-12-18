use crate::Known;
use std::collections::BTreeMap;

pub fn undeclared_test_file<V>(file: &str, declared: &BTreeMap<String, V>, listed: Option<Known>) -> bool {
    if declared.contains_key(file) {
        return false;
    }
    match listed {
        Some(said) => said == Known::Refused,
        None => cjin_cases::is_test_module_file(file),
    }
}
