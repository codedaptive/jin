use crate::{Ending, RunError};
use cjin_rows::Reason;

impl RunError {
    pub fn no_result(id: &str, reason: Reason, output: &str) -> Self {
        let mut message = format!("unknown test {id}");
        let lines: Vec<_> = output.trim_end().lines().rev().take(20).collect();
        for line in lines.into_iter().rev() {
            message.push('\n');
            message.push_str(line);
        }
        Self::from(Ending::Unknown { message, reason })
    }
}

#[cfg(test)]
#[path = "no_result_tests.rs"]
mod tests;
