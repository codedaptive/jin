const LINE_LIMIT: usize = 2048;

pub fn fault_line(
    time: &str,
    tool: &str,
    version: &str,
    reason: &str,
    folder: &str,
    minutes_lost: f64,
) -> String {
    let quote = |s: &str| serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into());
    let prefix = format!(
        r#"{{"time":{},"tool":{},"version":{},"reason":{},"folder":"#,
        quote(time), quote(tool), quote(version), quote(reason)
    );
    let minutes = if !minutes_lost.is_finite() || minutes_lost <= 0.0 {
        0.0
    } else if minutes_lost.fract() == 0.0 {
        minutes_lost
    } else {
        (minutes_lost * 10.0).floor() / 10.0
    };
    let suffix = format!(r#","minutes_lost":{minutes:.1}}}"#);
    let mut budget = LINE_LIMIT.saturating_sub(prefix.len() + suffix.len() + 2);
    let mut start = folder.len();
    for (index, ch) in folder.char_indices().rev() {
        let width = match ch {
            '"' | '\\' | '\n' | '\r' | '\t' | '\u{08}' | '\u{0c}' => 2,
            '\0'..='\u{1f}' => 6,
            _ => ch.len_utf8(),
        };
        if width > budget {
            break;
        }
        budget -= width;
        start = index;
    }
    format!("{prefix}{}{suffix}", quote(&folder[start..]))
}
