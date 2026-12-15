//! The level words.
use cjin_cases::JinConfig;

/// Err when a word in `levels` is not one word of lowercase letters, digits and hyphens, or when a word is listed
/// twice.
pub(super) fn check_levels(config: &JinConfig) -> Result<(), String> {
    for (i, word) in config.levels.iter().enumerate() {
        if !one_word(word) {
            return Err(format!("levels holds {word:?}; a level is one word of lowercase letters, digits and hyphens."));
        }
        if config.levels[..i].contains(word) {
            return Err(format!("levels lists {word} twice."));
        }
    }
    Ok(())
}

fn one_word(word: &str) -> bool {
    !word.is_empty() && word.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}
