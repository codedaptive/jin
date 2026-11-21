const IGNORING: &str = "tn: ignoring ~/.config/tensile/config.toml";

/// Whether the tokens-saved line is on, from the text of `~/.config/tensile/config.toml` (None: no file), and the
/// one warning for stderr when the file is ignored. The file holds one key, so this reads only what that key needs:
/// blank lines, `#` comments and `savings_line = true|false` with an optional trailing comment. An unknown key or a
/// line that does not parse ignores the whole file and keeps the default, on, so the user sees why their switch did
/// not take.
pub fn savings_switch(config: Option<&str>) -> (bool, Option<String>) {
    let mut on = true;
    for (index, raw) in config.unwrap_or("").lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            return (true, Some(format!("{IGNORING}: line {} does not parse", index + 1)));
        };
        let key = key.trim();
        if !is_bare_key(key) {
            return (true, Some(format!("{IGNORING}: line {} does not parse", index + 1)));
        }
        if key != "savings_line" {
            return (true, Some(format!("{IGNORING}: unknown key {key}")));
        }
        on = match value.trim() {
            "true" => true,
            "false" => false,
            _ => return (true, Some(format!("{IGNORING}: line {} does not parse", index + 1))),
        };
    }
    (on, None)
}

/// A TOML bare key: one or more ASCII letters, digits, `_` or `-`.
fn is_bare_key(key: &str) -> bool {
    !key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}
