/// The move time, in ms since the Unix epoch, that a `moved-results/` folder's name gives: `<millis>` or
/// `<millis>-<n>`, each part one or more ASCII digits. The `-<n>` part only tells apart moves in the same ms and is
/// read past. `None` for any other name, and for a time too large for a `u64`.
pub(super) fn moved_at_ms(name: &str) -> Option<u64> {
    // Digits are checked here because `u64::from_str` also takes a leading `+`.
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    let millis = match name.split_once('-') {
        Some((millis, n)) if digits(n) => millis,
        Some(_) => return None,
        None => name,
    };
    if !digits(millis) {
        return None;
    }
    millis.parse().ok()
}
