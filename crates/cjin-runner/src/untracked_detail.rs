use std::collections::BTreeSet;

pub fn untracked_detail(message: &str, untracked: &[String], subject: &str) -> String {
    let mut detail = message.to_owned();
    let mut seen = BTreeSet::new();
    for path in untracked {
        if seen.insert(path) {
            detail.push('\n');
            detail.push_str(path);
            detail.push_str(" was read by the ");
            detail.push_str(subject);
            detail.push_str(", and git does not track it.");
        }
    }
    detail
}

#[cfg(test)]
#[path = "untracked_detail_tests.rs"]
mod tests;
