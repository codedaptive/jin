pub(super) fn is_flag(word: &str, flags: &[&str]) -> bool {
    flags
        .iter()
        .any(|flag| word.strip_prefix(flag).is_some_and(|rest| rest.is_empty() || rest.starts_with('=')))
}
