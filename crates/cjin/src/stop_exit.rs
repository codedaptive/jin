pub(crate) fn stop_exit(code: i32, stopped: bool, error: &str) -> i32 {
    match code {
        _ if !stopped => code,
        1 | 4 if !error.contains("Jin was told to stop") => code,
        _ => 5,
    }
}
