pub(crate) fn stop_exit(code: i32, stopped: bool) -> i32 {
    if stopped && !matches!(code, 1 | 4) { 5 } else { code }
}
