use super::config_value;

/// The value of the switch `key` (default on), from the text of `~/.config/ccjin/config.toml` (None: no file), and
/// the one warning for stderr when the file is ignored. The switches are `savings_line` (the tokens-saved line) and
/// `stats` (the record of runs); `config_value` reads the file. An ignored file keeps the default, on.
pub fn savings_switch(config: Option<&str>, key: &str) -> (bool, Option<String>) {
    match config_value(config, key) {
        Ok(value) => (value.unwrap_or(true), None),
        Err(warning) => (true, Some(warning)),
    }
}
