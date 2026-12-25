pub(crate) fn held_open_said(
    verb: impl FnOnce() -> i32,
    take: impl FnOnce() -> Option<String>,
    out: &mut dyn std::io::Write,
) -> i32 {
    let code = verb();
    if let Some(line) = take() {
        let _ = writeln!(out, "{line}");
    }
    code
}
