const IGNORING: &str = "ccjin: ignoring ~/.config/ccjin/config.toml";
/// The keys the config file may hold.
const KNOWN: [&str; 3] = ["moot", "savings_line", "stats"];

/// The value of `key` in the text of `~/.config/ccjin/config.toml` (None: no file): Ok(Some(v)) when `key = v` is set
/// (the last one wins), Ok(None) when it is not set, and Err with the one warning for stderr when the file is
/// ignored. The file holds three keys, `moot`, `savings_line` and `stats`, so this reads only what they need: blank
/// lines, `#` comments and `<key> = true|false` with an optional trailing comment. An unknown key or a line that does
/// not parse ignores the whole file, so the user sees why their setting did not take.
pub fn config_value(config: Option<&str>, key: &str) -> Result<Option<bool>, String> {
    let mut found = None;
    for (index, raw) in config.unwrap_or("").lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let unparsed = || format!("{IGNORING}: line {} does not parse", index + 1);
        let Some((name, value)) = line.split_once('=') else { return Err(unparsed()) };
        let name = name.trim();
        if !is_bare_key(name) {
            return Err(unparsed());
        }
        if !KNOWN.contains(&name) {
            return Err(format!("{IGNORING}: unknown key {name}"));
        }
        let value = match value.trim() {
            "true" => true,
            "false" => false,
            _ => return Err(unparsed()),
        };
        if name == key {
            found = Some(value);
        }
    }
    Ok(found)
}

/// A TOML bare key: one or more ASCII letters, digits, `_` or `-`.
fn is_bare_key(key: &str) -> bool {
    !key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}
