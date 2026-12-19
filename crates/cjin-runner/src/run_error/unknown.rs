use super::RunError;

impl RunError {
    pub fn unknown(id: &str) -> Self {
        Self::Pending { message: format!("unknown test {id}"), fault: None, tracer_fault: false, tree_changed: false, retry_on_change: None, reads: Vec::new() }
    }
}

#[cfg(test)]
#[path = "unknown_tests.rs"]
mod tests;
