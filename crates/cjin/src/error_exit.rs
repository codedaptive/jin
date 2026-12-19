pub(crate) fn error_exit(error: &str, stopped: bool, allow_finding: bool) -> (i32, String, bool) {
    let (tag, detail) = error.split_once(':')
        .filter(|(tag, _)| !tag.is_empty() && tag.bytes().all(|b| b.is_ascii_digit()))
        .unwrap_or(("", error));
    if stopped && error.contains("Jin was told to stop") {
        return (5, detail.to_owned(), true);
    }
    if tag == "1" && allow_finding {
        return (1, detail.to_owned(), false);
    }
    let mut message = detail.to_owned();
    if !detail.lines().any(|line| line.starts_with("tool fault:")) {
        message.push_str("\ntool fault: internal; slower path: the tests run by their own tool, without Jin");
    }
    (4, message, false)
}
