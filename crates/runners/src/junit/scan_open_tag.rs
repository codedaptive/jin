use super::is_xml_name::is_xml_name;
use super::open_tag::OpenTag;
use super::scan_attribute::scan_attribute;
use super::skip_space::skip_space;

/// Reads the open tag that starts `tag`, `<name attr="v" ...>` or `<name ... />`, its `<` at byte `at` of the file.
/// The tag's `end` and the offset an error names are the file's byte offsets.
pub(crate) fn scan_open_tag(tag: &str, at: usize) -> Result<OpenTag, String> {
    let name_end = tag[1..].find(|c: char| c == '/' || c == '>' || c.is_whitespace()).map_or(tag.len(), |i| 1 + i);
    let name = &tag[1..name_end];
    if !is_xml_name(name) {
        return Err(format!("bad element name {name:?} at byte {at}"));
    }
    let open = |attrs, self_closing, end: usize| OpenTag { name: name.to_string(), attrs, self_closing, end: at + end };
    let mut attrs = Vec::new();
    let mut pos = name_end;
    loop {
        let next = skip_space(tag, pos);
        let rest = &tag[next..];
        if rest.starts_with('>') {
            return Ok(open(attrs, false, next + 1));
        }
        if rest.starts_with("/>") {
            return Ok(open(attrs, true, next + 2));
        }
        if rest.is_empty() || rest.starts_with('<') {
            return Err(format!("unclosed tag <{name}> at byte {at}"));
        }
        if next == pos {
            return Err(format!("no space before an attribute in <{name}> at byte {}", at + next));
        }
        let (attr, after) = scan_attribute(rest, at + next)?;
        attrs.push(attr);
        pos = after - at;
    }
}
