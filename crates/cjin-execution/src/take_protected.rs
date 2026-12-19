use std::collections::BTreeSet;

pub fn take_protected(unseen: &mut Vec<String>) -> BTreeSet<String> {
    let programs = unseen.iter().filter_map(|entry| cjin_tracer::protected_program(entry)).map(String::from).collect();
    unseen.retain(|entry| cjin_tracer::protected_program(entry).is_none());
    programs
}
