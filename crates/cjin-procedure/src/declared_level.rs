use crate::header_declaration::header_declaration;

pub(crate) fn declared_level(bytes: &[u8]) -> Option<String> {
    let (start, end) = header_declaration(bytes)?;
    let line = std::str::from_utf8(&bytes[start..end]).ok()?;
    line.split_whitespace().skip_while(|w| !w.ends_with("codechi:test")).nth(1).map(str::to_string)
}
