pub fn log_unreadable(id: &str, error: &std::io::Error) -> String {
    format!("the log of receipt {id} cannot be read: {error}")
}
