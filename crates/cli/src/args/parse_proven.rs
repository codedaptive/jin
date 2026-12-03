use super::{option_error::option_error, time_value::time_value, ProvenArgs, UsageError};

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
            "--flaky-ok" => args.flaky_ok = true,
            w if w == "--max-age" || w.starts_with("--max-age=") => {
                args.max_age_ms = Some(time_value("--max-age", w, &mut rest, "proven")?)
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
