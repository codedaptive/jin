pub fn read_name(written: &str) -> Option<&str> {
    match written {
        "." => Some(""),
        "" => None,
        _ => Some(written),
    }
}

#[cfg(test)]
#[path = "read_name_tests.rs"]
mod read_name_tests;
