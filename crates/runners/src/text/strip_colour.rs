use std::iter::Peekable;
use std::str::Chars;

const ESC: char = '\u{1b}';
const BEL: char = '\u{07}';

/// `text` without its terminal escape sequences, so a reader matches the words a person saw. Removes ECMA-48
/// control sequences (ESC `[`, parameter bytes 0x30-0x3F, intermediate bytes 0x20-0x2F, one final byte
/// 0x40-0x7E) and operating system commands (ESC `]` up to BEL or ESC `\`). Any other text, an ESC that starts
/// neither included, is left as it is.
pub fn strip_colour(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != ESC {
            out.push(c);
            continue;
        }
        match chars.peek() {
            Some('[') => {
                chars.next();
                skip_control_sequence(&mut chars);
            }
            Some(']') => {
                chars.next();
                skip_os_command(&mut chars);
            }
            _ => out.push(c),
        }
    }
    out
}

/// Skips a control sequence's bytes after ESC `[`. A sequence cut short loses only the bytes that fit its form;
/// the byte that broke it stays as text.
fn skip_control_sequence(chars: &mut Peekable<Chars<'_>>) {
    while chars.next_if(|c| ('\u{30}'..='\u{3f}').contains(c)).is_some() {}
    while chars.next_if(|c| ('\u{20}'..='\u{2f}').contains(c)).is_some() {}
    chars.next_if(|c| ('\u{40}'..='\u{7e}').contains(c));
}

/// Skips an operating system command's bytes after ESC `]`, through its BEL or ESC `\`. One that never ends runs to
/// the end of the text, as a terminal would treat it.
fn skip_os_command(chars: &mut Peekable<Chars<'_>>) {
    while let Some(c) = chars.next() {
        if c == BEL || (c == ESC && chars.next_if_eq(&'\\').is_some()) {
            return;
        }
    }
}
