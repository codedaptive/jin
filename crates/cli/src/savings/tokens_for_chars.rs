/// Estimated tokens for `chars` characters: chars / 4 rounded half up, as graft counts (2,161,007 -> 540,252).
pub fn tokens_for_chars(chars: u64) -> u64 {
    chars.saturating_add(2) / 4
}
