const IGNORING: &str = "ccjin: ignoring ~/.config/ccjin/config.toml";
/// The keys the config file may hold.
const KNOWN: [&str; 2] = ["savings_line", "stats"];

/// The value of the switch `key` (default on), from the text of `~/.config/ccjin/config.toml` (None: no file), and
/// the one warning for stderr when the file is ignored. The file holds two keys, `savings_line` (the tokens-saved
/// line) and `stats` (the record of runs), so this reads only what they need: blank lines, `#` comments and
/// `<key> = true|false` with an optional trailing comment. An unknown key or a line that does not parse ignores the
/// whole file and keeps the default, on, so the user sees why their switch did not take.
pub fn savings_switch(config: Option<&str>, key: &str) -> (bool, Option<String>) {
    let mut on = true;
    for (index, raw) in config.unwrap_or("").lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let Some((name, value)) = line.split_once('=') else {
            return (true, Some(format!("{IGNORING}: line {} does not parse", index + 1)));
        };
        let name = name.trim();
        if !is_bare_key(name) {
            return (true, Some(format!("{IGNORING}: line {} does not parse", index + 1)));
        }
        if !KNOWN.contains(&name) {
            return (true, Some(format!("{IGNORING}: unknown key {name}")));
        }
        let value = match value.trim() {
            "true" => true,
            "false" => false,
            _ => return (true, Some(format!("{IGNORING}: line {} does not parse", index + 1))),
        };
        if name == key {
            on = value;
        }
    }
    (on, None)
}

/// A TOML bare key: one or more ASCII letters, digits, `_` or `-`.
fn is_bare_key(key: &str) -> bool {
    !key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}
