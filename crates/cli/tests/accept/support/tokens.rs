/// Tokens for a count of characters as the saving counts them (SPEC-savings, "The numbers"): characters / 4, rounded
/// half up, so 2,161,007 characters are 540,252 tokens.
pub fn tokens(chars: usize) -> u64 {
    (chars as u64 + 2) / 4
}
