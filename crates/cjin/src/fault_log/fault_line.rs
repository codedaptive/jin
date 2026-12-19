pub(crate) fn fault_line(time: &str, tool: &str, version: &str, reason: &str, folder: &str, minutes: f64) -> String {
    let quote = |s: &str| serde_json::to_string(s).unwrap_or_default();
    let prefix = format!(r#"{{"time":{},"tool":{},"version":{},"reason":{},"folder":"#, quote(time), quote(tool), quote(version), quote(reason));
    let suffix = format!(r#","minutes_lost":{minutes:.1}}}"#);
    let budget = 2048usize.saturating_sub(prefix.len() + suffix.len() + 2);
    let mut start = folder.len();
    let mut left = budget;
    for (index, ch) in folder.char_indices().rev() {
        let bytes = match ch {
            '"' | '\\' | '\n' | '\r' | '\t' | '\u{8}' | '\u{c}' => 2,
            '\0'..='\u{1f}' => 6,
            _ => ch.len_utf8(),
        };
        if bytes > left {
            break;
        }
        left -= bytes;
        start = index;
    }
    format!("{prefix}{}{suffix}", quote(&folder[start..]))
}
