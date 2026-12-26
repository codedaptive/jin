use crate::ending_starts::ENDING_STARTS;

pub fn ending_line(line: &str) -> bool {
    ENDING_STARTS.iter().any(|start| line.starts_with(start))
}
