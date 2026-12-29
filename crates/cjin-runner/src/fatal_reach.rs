use cjin_cases::{ToolFault, NO_TEMP_FOLDER, STORE_NOT_READY};

const BUILD_FAILED: &str = "1:";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FatalReach {
    Root,
    Runner,
    EveryLaunch,
}

impl FatalReach {
    pub fn strip_build_failed(line: &str) -> &str {
        line.strip_prefix(BUILD_FAILED).unwrap_or(line)
    }

    pub fn of(line: &str) -> FatalReach {
        if line.starts_with(BUILD_FAILED) {
            return Self::Root;
        }
        match ToolFault::from_text(line) {
            Some(fault) if matches!(fault.reason.as_str(), NO_TEMP_FOLDER | STORE_NOT_READY) => Self::EveryLaunch,
            Some(_) if ToolFault::is_read_only_refusal(line) => Self::EveryLaunch,
            _ => Self::Runner,
        }
    }
}

#[cfg(test)]
#[path = "fatal_reach_tests.rs"]
mod tests;
