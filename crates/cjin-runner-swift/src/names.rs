//! Which file of a test target declares a listed test. `swift test list` names a test (`Module.Class/test`,
//! `Module.function()`, `Module.Suite/function()`) but not its file; the file is the one of the target that declares
//! the type the test sits in, or, for a free function, the function. Only declarations are looked for, by name.

/// The file of `files` (a test target's Swift files, with their text) that declares the test `id` of module
/// `module`; None when no file or more than one declares it.
pub fn file_of(module: &str, id: &str, files: &[(String, String)]) -> Option<String> {
    let rest = id.strip_prefix(module)?.strip_prefix('.')?;
    let (owner, function) = match rest.split_once('/') {
        Some((owner, rest)) => (Some(owner.rsplit('.').next().unwrap_or(owner)), rest.rsplit('/').next().unwrap_or(rest)),
        None => (None, rest),
    };
    let function = function.split('(').next().unwrap_or(function);
    let declares = |text: &str, keywords: &[&str], name: &str| {
        text.lines().any(|line| {
            let words: Vec<&str> = line.split(|c: char| !(c.is_alphanumeric() || c == '_')).filter(|w| !w.is_empty()).collect();
            words.windows(2).any(|pair| keywords.contains(&pair[0]) && pair[1] == name)
        })
    };
    let pick = |keywords: &[&str], name: &str| -> Option<String> {
        let found: Vec<&String> = files.iter().filter(|(_, text)| declares(text, keywords, name)).map(|(path, _)| path).collect();
        match found.as_slice() {
            [one] => Some((*one).clone()),
            [] => None,
            many => {
                let holding: Vec<&&String> = many.iter()
                    .filter(|path| files.iter().any(|(p, text)| p == **path && declares(text, &["func"], function))).collect();
                (holding.len() == 1).then(|| (*holding[0]).clone())
            }
        }
    };
    match owner {
        Some(owner) => pick(&["class", "struct", "enum", "actor"], owner).or_else(|| pick(&["extension"], owner)),
        None => pick(&["func"], function),
    }
}
