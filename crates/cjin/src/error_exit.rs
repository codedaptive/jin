use crate::internal_path::INTERNAL_PATH;

pub(crate) fn error_exit(error: &str, allow_finding: bool, outranked: bool) -> (i32, String) {
    let (tag, detail) = error.split_once(':')
        .filter(|(tag, _)| !tag.is_empty() && tag.bytes().all(|b| b.is_ascii_digit()))
        .unwrap_or(("", error));
    let faulted = detail.lines().any(|line| line.starts_with("tool fault:"));
    let unsaved = crate::save_failed::save_failed(error);
    let told = cjin_runner::ended_by_stop(error);
    if told && !faulted && !unsaved {
        return (if outranked { 4 } else { 5 }, detail.to_owned());
    }
    if tag == "1" && allow_finding {
        return (1, detail.to_owned());
    }
    let message = if faulted {
        detail.to_owned()
    } else if unsaved {
        crate::store_not_ready::store_not_ready(detail).split_off("4:".len())
    } else {
        format!("{detail}\ntool fault: internal; slower path: {INTERNAL_PATH}")
    };
    (4, message)
}
