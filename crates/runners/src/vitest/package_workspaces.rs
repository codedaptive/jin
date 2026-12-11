//! `package_workspaces`: the workspace patterns a package.json or yarn.json declares, read as yarn 1 reads them.

use std::iter::Peekable;
use std::str::Chars;

use super::json_string::json_string;

type Cursor<'a> = Peekable<Chars<'a>>;

/// A JSON value with only what this reader needs: a number, `true`, `false` and `null` are all `Scalar`.
enum Value {
    Text(String),
    List(Vec<Value>),
    Map(Vec<(String, Value)>),
    Scalar,
}

/// The patterns the top-level `workspaces` of the manifest `text` declares, as yarn 1's `extractWorkspaces`
/// reads them: an array of strings gives them (`[]` gives an empty list, which still makes the folder a workspace
/// root); an object gives its `packages` array. None for an object with no `packages`, any other value, an array
/// holding a non-string, no `workspaces` key, or text that is not one JSON object. Every other key's value is
/// skipped however nested. A repeated key gives its last value, as `JSON.parse` does; a leading byte order mark is
/// dropped, as yarn's `stripBOM` does. The crate has no JSON library, so this reads only the little it needs.
pub(crate) fn package_workspaces(text: &str) -> Option<Vec<String>> {
    let mut chars = text.strip_prefix('\u{feff}').unwrap_or(text).chars().peekable();
    let document = value(&mut chars)?;
    skip_space(&mut chars);
    if chars.next().is_some() {
        return None;
    }
    let Value::Map(members) = document else { return None };
    let list = match last(members, "workspaces")? {
        Value::List(list) => list,
        Value::Map(members) => match last(members, "packages")? {
            Value::List(list) => list,
            _ => return None,
        },
        _ => return None,
    };
    list.into_iter().map(|item| if let Value::Text(text) = item { Some(text) } else { None }).collect()
}

/// The value of the last member named `key`.
fn last(members: Vec<(String, Value)>, key: &str) -> Option<Value> {
    members.into_iter().rev().find(|(name, _)| name == key).map(|(_, value)| value)
}

/// JSON's whitespace: space, tab, line feed and carriage return.
fn skip_space(chars: &mut Cursor<'_>) {
    while chars.next_if(|c| matches!(c, ' ' | '\t' | '\n' | '\r')).is_some() {}
}

/// One value after any whitespace; None for malformed text.
fn value(chars: &mut Cursor<'_>) -> Option<Value> {
    skip_space(chars);
    match chars.peek()? {
        '"' => json_string(chars).map(Value::Text),
        '[' => {
            chars.next();
            entries(chars, ']', value).map(Value::List)
        }
        '{' => {
            chars.next();
            entries(chars, '}', member).map(Value::Map)
        }
        _ => scalar(chars),
    }
}

/// One `"key": value` member of an object.
fn member(chars: &mut Cursor<'_>) -> Option<(String, Value)> {
    skip_space(chars);
    let key = json_string(chars)?;
    skip_space(chars);
    chars.next_if_eq(&':')?;
    Some((key, value(chars)?))
}

/// The comma-separated entries of an array or object, each read by `entry`, after its opening bracket to `close`.
fn entries<T>(chars: &mut Cursor<'_>, close: char, entry: fn(&mut Cursor<'_>) -> Option<T>) -> Option<Vec<T>> {
    let mut found = Vec::new();
    skip_space(chars);
    if chars.next_if_eq(&close).is_some() {
        return Some(found);
    }
    loop {
        found.push(entry(chars)?);
        skip_space(chars);
        match chars.next()? {
            ',' => {}
            c if c == close => return Some(found),
            _ => return None,
        }
    }
}

/// A number, `true`, `false` or `null`. A number follows JSON's grammar,
/// `-?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][+-]?[0-9]+)?`, read from the whole run of characters that could belong to one, so
/// `01`, `1.`, `1-2` or `1.2.3` is malformed.
fn scalar(chars: &mut Cursor<'_>) -> Option<Value> {
    let mut token = String::new();
    while let Some(c) = chars.next_if(|c| c.is_ascii_alphanumeric() || "+-.".contains(*c)) {
        token.push(c);
    }
    (number(&token) || ["true", "false", "null"].contains(&token.as_str())).then_some(Value::Scalar)
}

/// Whether `token` is one JSON number, whole.
fn number(token: &str) -> bool {
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    let unsigned = token.strip_prefix('-').unwrap_or(token);
    let (mantissa, exponent) = match unsigned.find(['e', 'E']) {
        Some(at) => (&unsigned[..at], Some(&unsigned[at + 1..])),
        None => (unsigned, None),
    };
    let (whole, fraction) = match mantissa.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (mantissa, None),
    };
    digits(whole)
        && (whole == "0" || !whole.starts_with('0'))
        && fraction.is_none_or(digits)
        && exponent.is_none_or(|e| digits(e.strip_prefix(['+', '-']).unwrap_or(e)))
}
