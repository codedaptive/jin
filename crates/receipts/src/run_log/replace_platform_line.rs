pub(crate) fn replace_platform_line(text: &str, line: &str) -> String {
    let platform = platform_of(line);
    let mut kept: Vec<&str> = Vec::new();
    let mut placed = false;
    for existing in text.lines().filter(|existing| !existing.is_empty()) {
        if platform_of(existing) != platform {
            kept.push(existing);
        } else if !placed {
            kept.push(line);
            placed = true;
        }
    }
    if !placed {
        kept.push(line);
    }
    kept.iter().map(|kept_line| format!("{kept_line}\n")).collect()
}

fn platform_of(line: &str) -> Option<&str> {
    line.split(' ').nth(1)
}
