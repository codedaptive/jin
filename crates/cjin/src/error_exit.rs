use crate::internal_path::INTERNAL_PATH;

pub(crate) fn error_exit(error: &str, allow_finding: bool) -> (i32, String, bool) {
    let (tag, detail) = error.split_once(':')
        .filter(|(tag, _)| !tag.is_empty() && tag.bytes().all(|b| b.is_ascii_digit()))
        .unwrap_or(("", error));
    let ended = cjin_runner::ended_by_stop(error);
    if ended && tag == "4" && cjin_cases::ToolFault::from_text(detail).is_some() {
        return (4, detail.to_owned(), true);
    }
    if ended {
        let said: Vec<&str> = detail.lines().filter(|line| !line.starts_with("tool fault:")).collect();
        return (5, said.join("\n"), true);
    }
    if tag == "1" && allow_finding {
        return (1, detail.to_owned(), false);
    }
    let message = if detail.lines().any(|line| line.starts_with("tool fault:")) {
        detail.to_owned()
    } else {
        format!("{detail}\ntool fault: internal; slower path: {INTERNAL_PATH}")
    };
    (4, message, false)
}
