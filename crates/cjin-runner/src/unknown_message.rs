pub struct UnknownMessage;

const SEPARATOR: char = '\n';

impl UnknownMessage {
    pub fn build(id: &str, output: &str) -> String {
        if output.is_empty() {
            format!("unknown test {id}")
        } else {
            format!("unknown test {id}{SEPARATOR}{output}")
        }
    }

    pub fn header(message: &str) -> &str {
        Self::parts(message).0
    }

    pub fn output(message: &str) -> &str {
        Self::parts(message).1
    }

    fn parts(message: &str) -> (&str, &str) {
        message.split_once(SEPARATOR).unwrap_or((message, ""))
    }
}

#[cfg(test)]
#[path = "unknown_message_tests.rs"]
mod tests;
