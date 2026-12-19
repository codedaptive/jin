use crate::header_declaration::header_declaration;
use crate::Declared;

pub fn declared_level(text: &[u8], levels: &[String]) -> Declared {
    let Some((start, end)) = header_declaration(text) else { return Declared::Undeclared };
    let line = String::from_utf8_lossy(&text[start..end]);
    let Some(word) = line.split_whitespace().next_back() else { return Declared::Undeclared };
    if levels.iter().any(|level| level == word) {
        Declared::Listed(word.to_string())
    } else {
        Declared::Unlisted(word.to_string())
    }
}
