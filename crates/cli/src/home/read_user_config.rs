use std::fs;
use std::path::Path;

/// The text of `{home}/.config/ccjin/config.toml`; None when there is no home or the file is missing or unreadable.
pub fn read_user_config(home: Option<&Path>) -> Option<String> {
    fs::read_to_string(home?.join(".config/ccjin/config.toml")).ok()
}
