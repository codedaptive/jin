use crate::internal_path::INTERNAL_PATH;

pub(crate) fn error_exit(error: &str, allow_finding: bool) -> (i32, String, bool) {
    let (tag, detail) = error.split_once(':')
        .filter(|(tag, _)| !tag.is_empty() && tag.bytes().all(|b| b.is_ascii_digit()))
        .unwrap_or(("", error));
    let has_fault = detail.lines().any(|line| line.starts_with("tool fault:"));
    if cjin_runner::ended_by_stop(error) {
        return (if has_fault { 4 } else { 5 }, detail.to_owned(), true);
    }
    if tag == "1" && allow_finding {
        return (1, detail.to_owned(), false);
    }
    if cjin_runner::at_bound(error) && !has_fault {
        return (5, detail.to_owned(), false);
    }
    let message = if has_fault {
        detail.to_owned()
    } else {
        format!("{detail}\ntool fault: internal; slower path: {INTERNAL_PATH}")
    };
    (4, message, false)
}
