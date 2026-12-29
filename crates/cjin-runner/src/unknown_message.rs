pub struct UnknownMessage;

impl UnknownMessage {
    pub fn build(id: &str, output: &str) -> String {
        if output.is_empty() {
            format!("unknown test {id}")
        } else {
            format!("unknown test {id}\n{output}")
        }
    }

    pub fn output(message: &str) -> &str {
        message.split_once('\n').map_or("", |(_, output)| output)
    }
}

#[cfg(test)]
#[path = "unknown_message_tests.rs"]
mod tests;
