use super::{option_error::option_error, ProvenArgs, UsageError};

/// `tn proven`'s words after the verb: exactly one commit.
pub(crate) fn parse_proven(words: &[String]) -> Result<ProvenArgs, UsageError> {
    let mut args = ProvenArgs::default();
    let mut commits = Vec::new();
    for word in words {
        match word.as_str() {
            "--json" => args.json = true,
            "--sealed" => args.sealed = true,
            w if w.starts_with('-') => return Err(option_error(w, "proven")),
            _ => commits.push(word.clone()),
        }
    }
    match commits.as_slice() {
        [commit] => Ok(ProvenArgs { commit: commit.clone(), ..args }),
        [] => Err(UsageError {
            what: "tn proven needs a commit".to_string(),
            fix: "tn proven HEAD".to_string(),
        }),
        _ => Err(UsageError {
            what: "tn proven takes one commit".to_string(),
            fix: "tn proven <commit>".to_string(),
        }),
    }
}
