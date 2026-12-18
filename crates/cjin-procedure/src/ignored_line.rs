pub(crate) fn ignored_line(count: usize) -> Option<String> {
    if count == 0 {
        return None;
    }
    let noun = if count == 1 { "test" } else { "tests" };
    Some(format!("{count} ignored {noun} not run; --include-ignored to run them"))
}
