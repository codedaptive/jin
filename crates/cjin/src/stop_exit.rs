pub(crate) fn stop_exit(code: i32, stopped: bool) -> i32 {
    match (code, stopped) {
        (0 | 1 | 4, _) | (_, false) => code,
        _ => 5,
    }
}
