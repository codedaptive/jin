use super::decode_entities::decode_entities;
use super::is_xml_name::is_xml_name;
use super::skip_space::skip_space;

/// Reads one attribute, `name="value"` or `name='value'`, starting at byte `start` of `text`. Gives the name, the
/// value with its entities decoded, and the byte offset just past the closing quote.
pub(crate) fn scan_attribute(text: &str, start: usize) -> Result<((String, String), usize), String> {
    let name_end = text[start..]
        .find(|c: char| c == '=' || c == '>' || c == '/' || c.is_whitespace())
        .map_or(text.len(), |i| start + i);
    let name = &text[start..name_end];
    if !is_xml_name(name) {
        return Err(format!("bad attribute name {name:?} at byte {start}"));
    }
    let equals = skip_space(text, name_end);
    if !text[equals..].starts_with('=') {
        return Err(format!("attribute {name} has no value at byte {start}"));
    }
    let quote_at = skip_space(text, equals + 1);
    let quote = match text[quote_at..].chars().next() {
        Some(quote @ ('"' | '\'')) => quote,
        _ => return Err(format!("attribute {name} has an unquoted value at byte {quote_at}")),
    };
    let value_start = quote_at + 1;
    let value_len = text[value_start..]
        .find(quote)
        .ok_or_else(|| format!("unterminated value of attribute {name} at byte {quote_at}"))?;
    let raw = &text[value_start..value_start + value_len];
    if raw.contains('<') {
        return Err(format!("a '<' in the value of attribute {name} at byte {value_start}"));
    }
    let value = decode_entities(raw).map_err(|reason| format!("{reason} at byte {value_start}"))?;
    Ok(((name.to_string(), value), value_start + value_len + 1))
}
