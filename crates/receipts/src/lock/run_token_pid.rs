use super::RUN_TOKEN_INFIX;

pub(crate) fn run_token_pid(name: &str) -> Option<u32> {
    let (pid, hex) = name.split_once(RUN_TOKEN_INFIX)?;
    if hex.is_empty() || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    pid.parse().ok()
}
