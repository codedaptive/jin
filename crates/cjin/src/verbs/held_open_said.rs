pub(crate) fn held_open_said(
    verb: impl FnOnce() -> i32,
    take: impl FnOnce() -> Option<String>,
    say: &mut dyn FnMut(&str),
) -> i32 {
    let code = verb();
    if let Some(line) = take() {
        say(&line);
    }
    code
}
