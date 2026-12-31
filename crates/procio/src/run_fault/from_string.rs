use super::RunFault;

impl From<String> for RunFault {
    fn from(message: String) -> Self {
        Self::Failed(message)
    }
}

#[cfg(test)]
#[path = "from_string_tests.rs"]
mod tests;
