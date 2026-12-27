use crate::RunError;
use cjin_rows::Reason;

impl RunError {
    pub fn no_result(id: &str, reason: Reason, output: &str) -> Self {
        let mut message = format!("unknown test {id}");
        let output = output.trim_end();
        if !output.is_empty() {
            let start = output.rmatch_indices('\n').nth(19).map_or(0, |(i, _)| i + 1);
            message.push('\n');
            message.push_str(&output[start..]);
        }
        Self::Unknown { message, reason }
    }
}

#[cfg(test)]
#[path = "no_result_tests.rs"]
mod tests;
