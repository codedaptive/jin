pub(crate) fn header_declaration(bytes: &[u8]) -> Option<(usize, usize)> {
    let mut start = 0;
    while start < bytes.len() {
        let end = bytes[start..].iter().position(|b| *b == b'\n').map_or(bytes.len(), |n| start + n + 1);
        let line = std::str::from_utf8(&bytes[start..end]).ok()?.trim();
        if is_declaration(line) {
            return Some((start, end));
        }
        if !(line.is_empty() || is_line_comment(line)) {
            return None;
        }
        start = end;
    }
    None
}

fn is_line_comment(line: &str) -> bool {
    line.starts_with("//") || (line.starts_with('#') && !line.starts_with("#[") && !line.starts_with("#!["))
}

fn is_declaration(line: &str) -> bool {
    if !is_line_comment(line) {
        return false;
    }
    let rest = line.trim_start_matches('/').trim_start_matches('#').trim_start_matches('!');
    let Some(word) = rest.trim_start().strip_prefix("codechi:test") else { return false };
    word.starts_with(char::is_whitespace) && word.split_whitespace().count() == 1
}
