/// The test binary a colour-free header line opens a section for, or None for any other line; the lines after it,
/// up to the next header, are that binary's. cargo's `Running tests/api.rs (target/debug/deps/api-4d5e6f7a)`
/// gives `<file> <source>`, here `api-4d5e6f7a tests/api.rs`: the file is the bracketed path's last component
/// with only a Windows `.exe` removed. cargo's hash stays in it, since the hash is what tells two crates'
/// same-named targets apart, and the key is used only within one run's output, so it need not match across
/// machines. It needs the `.rs` source and the bracketed path, so a test that prints `Running ...` does not open
/// a section. `Doc-tests adder` gives itself. nextest's output blocks give the binary id, `adder`: the plain
/// `--- STDOUT:   adder tests::x ---` and `--- STDERR: ... ---`, and, when nextest retries, one try's
/// `--- TRY 2 STDOUT:   adder tests::x ---` and `--- TRY 2 STDERR: ... ---`, the try number all digits.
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

/// A test binary's file name from its path, without `.exe`: `target\debug\deps\api-4d5e6f.exe` gives `api-4d5e6f`.
fn file_name(path: &str) -> &str {
    let file = path.rsplit(['/', '\\']).next().unwrap_or(path);
    file.strip_suffix(".exe").unwrap_or(file)
}
