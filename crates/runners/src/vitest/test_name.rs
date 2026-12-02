/// The test's name, `<file> > <suite> > ... > <test>`, from the colour-free text vitest prints after a status mark
/// or `FAIL`; None when the text has no ` > ` and so names no test. The file is the last whitespace-separated word
/// before the first ` > `, which drops a project label (` engine ` in colour, `|engine|` without) or the typecheck
/// label ` TS ` printed before it, and loses a trailing `:<line>:<col>` (the test's place, printed with
/// `includeTaskLocation`), so the same test has one name in every line. Durations are not stripped: a `FAIL` line
/// has none, and a test may be named `waits 5ms`.
pub(crate) fn test_name(text: &str) -> Option<String> {
    let text = text.trim();
    let (before, after) = text.split_once(" > ")?;
    let file = before.split_whitespace().next_back()?;
    Some(format!("{} > {after}", without_place(file)))
}

/// `file` without a trailing `:<digits>:<digits>`.
fn without_place(file: &str) -> &str {
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    let mut parts = file.rsplitn(3, ':');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(col), Some(line), Some(rest)) if digits(col) && digits(line) => rest,
        _ => file,
    }
}
