use cjin_store::History;

pub fn unread_lines(history: &dyn History) -> Vec<String> {
    history.unread_calls().iter().map(ToString::to_string).collect()
}

#[cfg(test)]
#[path = "unread_lines_tests.rs"]
mod tests;
