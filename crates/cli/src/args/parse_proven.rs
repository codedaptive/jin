use super::{max_age_value::max_age_value, option_error::option_error, ProvenArgs, UsageError};

/// `ccjin proven`'s words after the verb: exactly one commit.
pub(crate) fn parse_proven(words: &[String]) -> Result<ProvenArgs, UsageError> {
    let mut args = ProvenArgs::default();
    let mut commits = Vec::new();
    let mut rest = words.iter();
    while let Some(word) = rest.next() {
        match word.as_str() {
            "--json" => args.json = true,
            "--sealed" => args.sealed = true,
            "--here" => args.here = true,
            w if w == "--max-age" || w.starts_with("--max-age=") => {
                args.max_age_ms = Some(max_age_value(w, &mut rest, "proven")?)
            }
            w if w.starts_with('-') => return Err(option_error(w, "proven")),
            _ => commits.push(word.clone()),
        }
    }
    match commits.as_slice() {
        [commit] => Ok(ProvenArgs { commit: commit.clone(), ..args }),
        [] => Err(UsageError {
            what: "ccjin proven needs a commit".to_string(),
            fix: "ccjin proven HEAD".to_string(),
        }),
        _ => Err(UsageError {
            what: "ccjin proven takes one commit".to_string(),
            fix: "ccjin proven <commit>".to_string(),
        }),
    }
}
