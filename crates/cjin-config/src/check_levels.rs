//! The level words and the level of each test root.
use cjin_cases::JinConfig;

/// Err when a word in `levels` is not one word of lowercase letters, digits and hyphens, when a word is listed
/// twice, or when a test root's level is not one of `levels`.
pub(super) fn check_levels(config: &JinConfig) -> Result<(), String> {
    for (i, word) in config.levels.iter().enumerate() {
        if !one_word(word) {
            return Err(format!("levels holds {word:?}; a level is one word of lowercase letters, digits and hyphens."));
        }
        if config.levels[..i].contains(word) {
            return Err(format!("levels lists {word} twice."));
        }
    }
    for runner in &config.runners {
        for root in &runner.roots {
            let Some(level) = &root.level else { continue };
            if !one_word(level) {
                return Err(format!("root {} has level {level:?}; a level is one word.", root.path));
            }
            if !config.levels.contains(level) {
                return Err(format!(
                    "root {} has level {level}, which levels does not list. List the level words, lowest first: levels = [\"zut\", \"zit\", \"rit\"].",
                    root.path
                ));
            }
        }
    }
    Ok(())
}

fn one_word(word: &str) -> bool {
    !word.is_empty() && word.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}
