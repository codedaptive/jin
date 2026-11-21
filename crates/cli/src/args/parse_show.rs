use super::{option_error::option_error, ShowArgs, UsageError};

/// `tn show`'s words after the verb: exactly one receipt id, passed through as written.
pub(crate) fn parse_show(words: &[String]) -> Result<ShowArgs, UsageError> {
    let mut args = ShowArgs::default();
    let mut ids = Vec::new();
    for word in words {
        match word.as_str() {
            "--log" => args.log = true,
            "--json" => args.json = true,
            w if w.starts_with('-') => return Err(option_error(w, "show")),
            _ => ids.push(word.clone()),
        }
    }
    match ids.as_slice() {
        [id] => Ok(ShowArgs { receipt: id.clone(), ..args }),
        [] => Err(UsageError {
            what: "tn show needs a receipt id".to_string(),
            fix: "tn status names each check's receipt".to_string(),
        }),
        _ => Err(UsageError {
            what: "tn show takes one receipt id".to_string(),
            fix: "tn show <receipt-id>".to_string(),
        }),
    }
}
