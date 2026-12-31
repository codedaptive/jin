use std::path::Path;

pub(crate) fn inputs_not_known(programs: &[&Path], why: &str) -> String {
    if programs.is_empty() {
        return why.to_owned();
    }
    let programs: Vec<_> = programs.iter().map(|program| program.display().to_string()).collect();
    format!("{} (inputs not known): {why}", programs.join(", "))
}

#[cfg(test)]
#[path = "inputs_not_known_tests.rs"]
mod tests;
