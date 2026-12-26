use std::collections::BTreeSet;

pub(crate) fn unreadable_line(file: &str, tests: &BTreeSet<String>) -> String {
    let dependents = if tests.is_empty() {
        "no test Jin knows depends on it".to_string()
    } else {
        format!("the tests that depend on it: {}", tests.iter().map(String::as_str).collect::<Vec<_>>().join(", "))
    };
    format!("{file} is unreadable (a FIFO, a socket or a device, a folder, or a file Jin may not read), so Jin cannot tell \
        whether it declares a level, and it runs as an undeclared test file; {dependents}.")
}
