use crate::ending_starts::ENDING_STARTS;

const CLI_TOLD: &str = "cjin was told to stop: ";

pub fn ending_line(line: &str) -> bool {
    ENDING_STARTS.iter().chain(&[CLI_TOLD]).any(|start| line.starts_with(start))
}
