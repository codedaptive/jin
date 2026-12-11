use super::{is_long_mixed_run, is_token_char, secret_token_start, secret_value_start, word_core};

/// Whether `word` looks like a key or token: a PEM `PRIVATE KEY` marker, a `name=value` or `name: value` whose
/// name holds a secret word, a token (`secret_token_start`) on its own, after a `_`, or as the value after an `=`
/// or lone `:`, or a run of token characters `is_long_mixed_run` takes for a key. The bias is toward masking; the
/// accepted limit is that an all-lowercase key with underscores that splits only into segments shorter than 16
/// characters reads as an identifier and is kept.
pub fn looks_secret(word: &str) -> bool {
    if word.contains("PRIVATE KEY") {
        return true;
    }
    if secret_value_start(word).is_some_and(|at| !word[at..].trim().is_empty()) {
        return true;
    }
    let (start, end) = word_core(word);
    secret_token_start(&word[start..end]).is_some() || word.split(|c: char| !is_token_char(c)).any(is_long_mixed_run)
}
