use cjin_ting::{Declaration, TingError};
use serde::Deserialize;

#[derive(Deserialize)]
struct Answer {
    groups: Vec<Group>,
    #[serde(default)]
    truncated: Option<Truncated>,
}

#[derive(Deserialize, Default)]
struct Truncated {
    #[serde(default)]
    files: u64,
    #[serde(default)]
    hits: u64,
}

#[derive(Deserialize)]
struct Group {
    path: String,
    symbol: Option<Symbol>,
    hits: Vec<Hit>,
}

#[derive(Deserialize)]
struct Symbol {
    name: String,
}

#[derive(Deserialize)]
struct Hit {
    text: String,
}

/// A `ccting grep --json` answer for declaration lines: each (name, declaration) found, and whether Ting cut it short.
pub(crate) struct Grep {
    pub found: Vec<(String, Declaration)>,
    pub truncated: bool,
}

/// Reads the names declared on the hit lines (`fn name`, `func name`), each with its file and its qualified name: the
/// symbol the line opens when its name ends with the declared one (`Owner.name` as `Owner::name`), else the name.
/// With `words`, every one of them written on a hit line is found there instead (the file's path as its qualified
/// name too).
pub(crate) fn parse_grep(text: &str, words: Option<&[String]>) -> Result<Grep, TingError> {
    let answer: Answer = serde_json::from_str(text).map_err(|e| TingError::Other(e.to_string()))?;
    let truncated = answer.truncated.is_some_and(|t| t.files > 0 || t.hits > 0);
    let mut found = Vec::new();
    for group in answer.groups {
        for hit in &group.hits {
            if let Some(words) = words {
                let written: Vec<&str> = hit.text.split(|c: char| !(c.is_alphanumeric() || c == '_')).collect();
                for word in words.iter().filter(|w| written.contains(&w.as_str())) {
                    found.push((word.clone(), Declaration { path: group.path.clone(), qualified: word.clone() }));
                }
                continue;
            }
            let Some(name) = declared_name(&hit.text) else { continue };
            let qualified = match &group.symbol {
                Some(symbol) if symbol.name == name || symbol.name.ends_with(&format!(".{name}")) => symbol.name.replace('.', "::"),
                _ => name.clone(),
            };
            found.push((name, Declaration { path: group.path.clone(), qualified }));
        }
    }
    Ok(Grep { found, truncated })
}

/// The name a line declares after `fn` or `func`, if any.
fn declared_name(line: &str) -> Option<String> {
    let words: Vec<&str> = line.split(|c: char| !(c.is_alphanumeric() || c == '_')).filter(|w| !w.is_empty()).collect();
    let at = words.iter().position(|w| *w == "fn" || *w == "func")?;
    words.get(at + 1).map(|w| w.to_string())
}
