pub(crate) fn preview(stdout: &str) -> &str {
    let text = stdout.trim();
    &text[..text.floor_char_boundary(200)]
}
