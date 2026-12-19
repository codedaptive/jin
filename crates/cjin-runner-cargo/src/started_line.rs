pub(super) fn started_line(base: &str, from: Option<&str>) -> String {
    match from {
        Some(commit) => format!("cargo: this build started from the Cargo build cache of commit {commit} (base {base})."),
        None => format!("cargo: this build started from no Cargo build cache (base {base})."),
    }
}

#[cfg(test)]
#[path = "started_line_tests.rs"]
mod tests;
