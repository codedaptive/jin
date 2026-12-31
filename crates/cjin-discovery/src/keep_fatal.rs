use crate::Refused;

pub(crate) fn keep_fatal(
    refused: &mut Refused,
    held: &mut Vec<(String, String, String)>,
    source: String,
    message: String,
    cause: String,
) {
    let cause = listing_cause(cause);
    let build = cause.starts_with("1:");
    match refused.fatal.as_deref().map(|first| first.starts_with("1:")) {
        Some(true) if !build => {
            refused.faulted.push((source, untagged(&cause)));
            return;
        }
        Some(false) if build => {
            for (root, line, fault) in held.drain(..) {
                refused.messages.retain(|m| m != &line);
                refused.faulted.push((root, untagged(&fault)));
            }
            refused.fatal = Some(cause.clone());
        }
        Some(_) => {}
        None => refused.fatal = Some(cause.clone()),
    }
    if !build {
        held.push((source, message.clone(), cause));
    }
    refused.messages.push(message);
}

fn untagged(fault: &str) -> String {
    fault.strip_prefix("4:").unwrap_or(fault).to_owned()
}

fn listing_cause(cause: String) -> String {
    if cause.starts_with("1:") {
        return cause;
    }
    let text = cause.trim_start_matches("3:");
    if cjin_cases::ToolFault::from_text(text).is_some() {
        format!("4:{text}")
    } else {
        cjin_cases::ToolFault::internal().error(text)
    }
}

#[cfg(test)]
#[path = "keep_fatal_tests.rs"]
mod keep_fatal_tests;
