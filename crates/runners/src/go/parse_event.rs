use std::iter::Peekable;
use std::str::Chars;

use super::go_event::GoEvent;

type Cursor<'a> = Peekable<Chars<'a>>;

/// The event on one line of `go test -json` output, or None when the line, trimmed, is not one flat JSON object
/// with a string `Action`. The keys `Action`, `Package`, `Test` and `Output` are read; any other key's string,
/// number, `true`, `false` or `null` value is skipped. A nested object or array, a missing `Action` or malformed
/// text gives None: test2json's events are flat, so anything else is not one of them. The crate has no JSON
/// library, so this reads only the shape test2json writes.
pub(crate) fn parse_event(line: &str) -> Option<GoEvent> {
    let mut chars = line.trim().chars().peekable();
    let (mut action, mut package, mut test, mut output) = (None, None, None, None);
    chars.next_if_eq(&'{')?;
    skip_space(&mut chars);
    if chars.next_if_eq(&'}').is_none() {
        loop {
            skip_space(&mut chars);
            let key = string(&mut chars)?;
            skip_space(&mut chars);
            chars.next_if_eq(&':')?;
            skip_space(&mut chars);
            let value = value(&mut chars)?;
            match key.as_str() {
                "Action" => action = value,
                "Package" => package = value,
                "Test" => test = value,
                "Output" => output = value,
                _ => {}
            }
            skip_space(&mut chars);
            match chars.next()? {
                ',' => continue,
                '}' => break,
                _ => return None,
            }
        }
    }
    if chars.next().is_some() {
        return None;
    }
    Some(GoEvent { action: action?, package, test, output })
}

fn skip_space(chars: &mut Cursor<'_>) {
    while chars.next_if(|c| c.is_ascii_whitespace()).is_some() {}
}

/// A value: Some(Some(text)) for a string, Some(None) for a number, `true`, `false` or `null`, None for anything
/// else (an object, an array, malformed text).
fn value(chars: &mut Cursor<'_>) -> Option<Option<String>> {
    if chars.peek() == Some(&'"') {
        return string(chars).map(Some);
    }
    let mut token = String::new();
    while let Some(c) = chars.next_if(|c| c.is_ascii_alphanumeric() || "+-.".contains(*c)) {
        token.push(c);
    }
    let number = token.starts_with(|c: char| c == '-' || c.is_ascii_digit())
        && token.chars().all(|c| c.is_ascii_digit() || "+-.eE".contains(c));
    (number || ["true", "false", "null"].contains(&token.as_str())).then_some(None)
}

/// A quoted string with its escapes decoded; None when it does not start with `"`, never ends, or holds an
/// escape JSON does not have.
fn string(chars: &mut Cursor<'_>) -> Option<String> {
    chars.next_if_eq(&'"')?;
    let mut text = String::new();
    loop {
        match chars.next()? {
            '"' => return Some(text),
            '\\' => text.push(escape(chars)?),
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

/// The character of a `\uXXXX` escape, read after its `u`. A high surrogate must be followed by `\u` and a low
/// one, the pair making one character outside the Basic Multilingual Plane; a lone surrogate gives None.
fn unicode(chars: &mut Cursor<'_>) -> Option<char> {
    let first = hex4(chars)?;
    if !(0xD800..0xDC00).contains(&first) {
        return char::from_u32(first);
    }
    chars.next_if_eq(&'\\')?;
    chars.next_if_eq(&'u')?;
    let second = hex4(chars)?;
    if !(0xDC00..0xE000).contains(&second) {
        return None;
    }
    char::from_u32(0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00))
}

fn hex4(chars: &mut Cursor<'_>) -> Option<u32> {
    (0..4).try_fold(0, |code, _| Some(code * 16 + chars.next()?.to_digit(16)?))
}
