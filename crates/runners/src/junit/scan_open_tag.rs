use super::is_xml_name::is_xml_name;
use super::open_tag::OpenTag;
use super::scan_attribute::scan_attribute;
use super::skip_space::skip_space;

/// Reads the open tag whose `<` is at byte `start` of `text`: `<name attr="v" ...>` or `<name ... />`.
pub(crate) fn scan_open_tag(text: &str, start: usize) -> Result<OpenTag, String> {
    let name_start = start + 1;
    let name_end = text[name_start..]
        .find(|c: char| c == '/' || c == '>' || c.is_whitespace())
        .map_or(text.len(), |i| name_start + i);
    let name = &text[name_start..name_end];
    if !is_xml_name(name) {
        return Err(format!("bad element name {name:?} at byte {start}"));
    }
    let tag = |attrs, self_closing, end| OpenTag { name: name.to_string(), attrs, self_closing, end };
    let mut attrs = Vec::new();
    let mut pos = name_end;
    loop {
        let next = skip_space(text, pos);
        let rest = &text[next..];
        if rest.starts_with('>') {
            return Ok(tag(attrs, false, next + 1));
        }
        if rest.starts_with("/>") {
            return Ok(tag(attrs, true, next + 2));
        }
        if rest.is_empty() || rest.starts_with('<') {
            return Err(format!("unclosed tag <{name}> at byte {start}"));
        }
        if next == pos {
            return Err(format!("no space before an attribute in <{name}> at byte {next}"));
        }
        let (attr, after) = scan_attribute(text, next)?;
        attrs.push(attr);
        pos = after;
    }
}
