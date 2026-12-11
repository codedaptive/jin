use super::config_value;

/// The file's value of the switch `key`, from the text of `~/.config/ccjin/config.toml` (None: no file), and the one
/// warning for stderr when the file is ignored. The value is Some when the file sets `key = true|false` (the last one
/// wins) and None when it does not or when the file is ignored, so the caller decides what each means. The
/// switches are `savings_line` (the tokens-saved line) and `stats` (the record of runs); `config_value` reads the file.
pub fn savings_switch(config: Option<&str>, key: &str) -> (Option<bool>, Option<String>) {
    match config_value(config, key) {
        Ok(value) => (value, None),
        Err(warning) => (None, Some(warning)),
    }
}
