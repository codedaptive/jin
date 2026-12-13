pub(crate) fn has_path_attribute(source: &str) -> bool {
    source.match_indices("#[").any(|(at, _)| {
        let attr = source[at + 2..].trim_start();
        path_assignment(attr)
            || attr.strip_prefix("cfg_attr")
                .and_then(|tail| tail.trim_start().strip_prefix('('))
                .is_some_and(cfg_path)
    })
}

fn path_assignment(text: &str) -> bool {
    text.strip_prefix("path").is_some_and(|tail| tail.trim_start().starts_with('='))
}

fn cfg_path(contents: &str) -> bool {
    let mut depth = 1;
    let mut word = false;
    let mut quoted = false;
    let mut chars = contents.char_indices();
    while let Some((at, ch)) = chars.next() {
        match ch {
            '"' => quoted = !quoted,
            '\\' if quoted => { chars.next(); }
            _ if quoted => continue,
            '(' => depth += 1,
            ')' if depth == 1 => return false,
            ')' => depth -= 1,
            'p' if !word && path_assignment(&contents[at..]) => return true,
            _ => {}
        }
        word = ch == '_' || ch.is_alphanumeric();
    }
    false
}
