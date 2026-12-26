use super::RunFault;

impl RunFault {
    pub fn message(&self) -> &str {
        match self {
            RunFault::Stopped(_, message) | RunFault::Failed(message) => message,
        }
    }
}

#[cfg(test)]
#[path = "message_tests.rs"]
mod tests;
