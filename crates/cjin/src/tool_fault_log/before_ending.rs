pub(crate) fn before_ending(lines: &mut Vec<String>, line: String) {
    if lines.contains(&line) {
        return;
    }
    let ending = lines.iter().position(|element| {
        element.lines().any(|part| {
            part.starts_with("cjin: ") || cjin_report::ENDING_STARTS.iter().any(|start| part.starts_with(start))
        })
    });
    lines.insert(ending.unwrap_or(lines.len()), line);
}
