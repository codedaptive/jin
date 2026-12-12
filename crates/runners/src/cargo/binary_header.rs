pub(crate) fn binary_header(line: &str) -> Option<String> {
    let line = line.trim();
    if line.starts_with("Doc-tests ") {
        return Some(line.to_string());
    }
    if let Some(running) = line.strip_prefix("Running ") {
        let (source, path) = running.split_once(" (")?;
        let path = path.strip_suffix(')')?;
        return source.ends_with(".rs").then(|| format!("{} {source}", file_name(path)));
    }
    let block = line.strip_prefix("--- ")?.strip_suffix("---")?;
    let block = match block.strip_prefix("TRY ") {
        Some(attempt) => attempt.split_once(' ').filter(|(number, _)| number.parse::<u32>().is_ok())?.1,
        None => block,
    };
    let ids = block.strip_prefix("STDOUT:").or_else(|| block.strip_prefix("STDERR:"))?;
    ids.split_whitespace().next().map(str::to_string)
}

fn file_name(path: &str) -> &str {
    let file = path.rsplit(['/', '\\']).next().unwrap_or(path);
    file.strip_suffix(".exe").unwrap_or(file)
}
