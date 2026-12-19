use crate::header_declaration::header_declaration;

pub fn declared_level(text: &[u8], levels: &[String]) -> Option<String> {
    let (start, end) = header_declaration(text)?;
    let line = std::str::from_utf8(&text[start..end]).ok()?;
    let word = line.split_whitespace().skip_while(|w| !w.ends_with("codechi:test")).nth(1)?;
    levels.iter().any(|l| l == word).then(|| word.to_string())
}
