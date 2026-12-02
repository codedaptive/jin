use std::iter::Peekable;

use super::{
    claim_value::claim_value, option_error::option_error, tolerance_value::tolerance_value, ReproduceArgs,
    UsageError,
};

/// The forms `ccjin reproduce` takes: the fix of each refusal of its words.
const FORMS: &str =
    "ccjin reproduce <receipt> [--at <commit>], or ccjin reproduce --check <id> --at <commit> --claim <name>=<value>";

/// `ccjin reproduce`'s words after the verb: one receipt id with an optional `--at`, or `--check`, `--at` and `--claim`
/// together with no receipt id; `--tolerance` and `--json` go with either. Each option's value may follow it or be
/// joined with `=`.
pub(crate) fn parse_reproduce(words: &[String]) -> Result<ReproduceArgs, UsageError> {
    let mut args = ReproduceArgs::default();
    let mut receipts = Vec::new();
    let mut rest = words.iter().peekable();
    while let Some(word) = rest.next() {
        match word.split_once('=').map_or(word.as_str(), |(name, _)| name) {
            "--json" if word == "--json" => args.json = true,
            "--check" => args.check = Some(option_value(word, &mut rest)?),
            "--at" => args.at = Some(option_value(word, &mut rest)?),
            "--claim" => args.claim = Some(claim_value(&option_value(word, &mut rest)?)?),
            "--tolerance" => args.tolerance = Some(tolerance_value(word, &mut rest)?),
            name if name.starts_with('-') => return Err(option_error(word, "reproduce")),
            _ => receipts.push(word.clone()),
        }
    }
    match (receipts.as_slice(), &args.check, &args.at, &args.claim) {
        ([receipt], None, _, None) => Ok(ReproduceArgs { receipt: Some(receipt.clone()), ..args }),
        ([], Some(_), Some(_), Some(_)) => Ok(args),
        _ => Err(UsageError {
            what: "ccjin reproduce needs a receipt id, with --at <commit> if wanted, or --check <id> --at <commit> --claim \
                   <name>=<value>"
                .to_string(),
            fix: FORMS.to_string(),
        }),
    }
}

/// The value of an `--<option> <value>` or `--<option>=<value>` word. A missing or empty value is refused. A next
/// word that starts with `--` is not the value and is left in `rest`, so it is read as the option it is.
fn option_value<'a>(
    word: &str,
    rest: &mut Peekable<impl Iterator<Item = &'a String>>,
) -> Result<String, UsageError> {
    let (name, value) = match word.split_once('=') {
        Some((name, inline)) => (name, Some(inline.to_string())),
        None => (word, rest.next_if(|next| !next.starts_with("--")).cloned()),
    };
    value.filter(|value| !value.is_empty()).ok_or_else(|| UsageError {
        what: format!("{name} needs a value"),
        fix: FORMS.to_string(),
    })
}
