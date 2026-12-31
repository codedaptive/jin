use std::ffi::{c_int, OsStr};

pub(crate) fn jobserver_fds(makeflags: &OsStr, open: impl Fn(c_int) -> bool) -> Vec<c_int> {
    let winner = makeflags.to_str().unwrap_or_default().split_ascii_whitespace().rev().find_map(|word| {
        word.strip_prefix("--jobserver-auth=").or_else(|| word.strip_prefix("--jobserver-fds="))
    });
    let Some((read, write)) = winner.and_then(|value| value.split_once(',')) else {
        return Vec::new();
    };
    let [Some(read), Some(write)] = [read, write].map(|text| {
        text.bytes().all(|byte| byte.is_ascii_digit()).then(|| text.parse::<c_int>().ok())?
    }) else {
        return Vec::new();
    };
    [read, write].into_iter().filter(|&fd| fd >= 3 && open(fd)).collect()
}
