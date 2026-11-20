/// Whether `name` is usable as an XML element or attribute name: it starts with a letter, `_` or `:`, and goes on
/// with letters, digits, `-`, `.`, `_` or `:`. Letters and digits are Unicode ones, which covers XML's ranges
/// closely enough for reading results files.
pub(crate) fn is_xml_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|first| first.is_alphabetic() || first == '_' || first == ':')
        && chars.all(|c| c.is_alphanumeric() || matches!(c, '-' | '.' | '_' | ':'))
}
