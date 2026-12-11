//! `json_string`: one JSON string read from a character cursor, its escapes decoded.

use std::iter::Peekable;
use std::str::Chars;

type Cursor<'a> = Peekable<Chars<'a>>;

/// The quoted string at the cursor with its escapes decoded, leaving the cursor after its closing quote; None when it
/// does not start with a quote, never ends, holds a raw control character, holds an escape JSON does not have or
/// holds a lone surrogate.
pub(super) fn json_string(chars: &mut Cursor<'_>) -> Option<String> {
    chars.next_if_eq(&'"')?;
    let mut text = String::new();
    loop {
        match chars.next()? {
            '"' => return Some(text),
            '\\' => text.push(escape(chars)?),
            c if c < ' ' => return None,
            c => text.push(c),
        }
    }
}

/// The character an escape stands for, read after its backslash.
fn escape(chars: &mut Cursor<'_>) -> Option<char> {
    Some(match chars.next()? {
        c @ ('"' | '\\' | '/') => c,
        'b' => '\u{8}',
        'f' => '\u{c}',
        'n' => '\n',
        'r' => '\r',
        't' => '\t',
        'u' => unicode(chars)?,
        _ => return None,
    })
}

/// The character of a `\uXXXX` escape, read after its `u`; a surrogate pair makes one character, a lone surrogate
/// gives None.
fn unicode(chars: &mut Cursor<'_>) -> Option<char> {
    let first = hex4(chars)?;
    if !(0xD800..0xDC00).contains(&first) {
        return char::from_u32(first);
    }
    chars.next_if_eq(&'\\')?;
    chars.next_if_eq(&'u')?;
    let second = hex4(chars)?;
    (0xDC00..0xE000).contains(&second).then(|| char::from_u32(0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00)))?
}

fn hex4(chars: &mut Cursor<'_>) -> Option<u32> {
    (0..4).try_fold(0, |code, _| Some(code * 16 + chars.next()?.to_digit(16)?))
}
