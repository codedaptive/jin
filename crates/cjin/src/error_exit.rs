use cjin_cases::ToolFault;

pub(crate) fn error_exit(error: &str, allow_finding: bool) -> (i32, String, bool) {
    let (tag, detail) = error.split_once(':')
        .filter(|(tag, _)| !tag.is_empty() && tag.bytes().all(|b| b.is_ascii_digit()))
        .unwrap_or(("", error));
    if cjin_runner::ended_by_stop(error) {
        return (5, stop_message(detail), true);
    }
    if tag == "1" && allow_finding {
        return (1, detail.to_owned(), false);
    }
    let message = if detail.lines().any(|line| line.starts_with("tool fault:")) {
        detail.to_owned()
    } else {
        ToolFault::internal().error(detail)["4:".len()..].to_owned()
    };
    (4, message, false)
}

fn stop_message(detail: &str) -> String {
    let mut said = Vec::new();
    let mut in_fault = false;
    for line in detail.lines().rev() {
        if in_fault && (line.starts_with("command: ") || line.starts_with("path: ")) {
            continue;
        }
        in_fault = line.starts_with("tool fault:");
        if !in_fault {
            said.push(line);
        }
    }
    said.reverse();
    said.join("\n")
}
