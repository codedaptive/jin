use super::colour_stripper::ColourStripper;

/// `text` without its terminal escape sequences, so a reader matches the words a person saw. Removes ECMA-48
/// control sequences (ESC `[`, parameter bytes 0x30-0x3F, intermediate bytes 0x20-0x2F, one final byte
/// 0x40-0x7E) and operating system commands (ESC `]` up to BEL or ESC `\`, newlines included). Any other text, an
/// ESC that starts neither included, is left as it is. `RunLog::plain_lines` and go's transcript strip by the same
/// rule (`ColourStripper`) a piece at a time.
pub fn strip_colour(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut stripper = ColourStripper::default();
    for c in text.chars() {
        stripper.push(c, &mut out);
    }
    stripper.finish(&mut out);
    out
}
