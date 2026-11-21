use super::{option_error::option_error, InstallArgs, UsageError};
use crate::install::Harness;

/// `tn install`'s words after the verb: `--no-place`, `--short-name`, `-y`, `--json`, `--target <list>` (commas
/// between claude, codex and cursor; each kept once, in order), `--mode skill` and `--location local`. Any other value
/// of those, any other option and a word that is not an option are usage errors. A flag given twice keeps its last
/// value.
pub fn parse_install_args(words: &[String]) -> Result<InstallArgs, UsageError> {
    let mut args = InstallArgs::default();
    let mut rest = words.iter();
    while let Some(word) = rest.next() {
        match word.as_str() {
            "--no-place" => args.no_place = true,
            "--short-name" => args.short_name = true,
            "-y" => args.yes = true,
            "--json" => args.json = true,
            "--target" => args.targets = Some(targets(&value("--target", "claude,codex,cursor", &mut rest)?)?),
            "--mode" => only("--mode", &value("--mode", "skill", &mut rest)?, "skill")?,
            "--location" => {
                only("--location", &value("--location", "local", &mut rest)?, "local")?;
                args.local = true;
            }
            w if w.starts_with('-') => return Err(option_error(w, "install")),
            w => {
                return Err(UsageError {
                    what: format!("unexpected argument {w} for tn install"),
                    fix: "tn help".to_string(),
                })
            }
        }
    }
    Ok(args)
}

/// The word after `flag`. It is missing when `flag` is last or the next word starts with `-` (another flag, not a
/// value); the fix shows the form.
fn value<'a>(flag: &str, form: &str, rest: &mut impl Iterator<Item = &'a String>) -> Result<String, UsageError> {
    match rest.next() {
        Some(value) if !value.starts_with('-') => Ok(value.clone()),
        _ => Err(UsageError { what: format!("{flag} needs a value"), fix: format!("tn install {flag} {form}") }),
    }
}

/// The harnesses `list` names, each once in order; an unknown or empty name is a usage error naming it.
fn targets(list: &str) -> Result<Vec<Harness>, UsageError> {
    let mut chosen = Vec::new();
    for name in list.split(',') {
        let harness = Harness::from_name(name).ok_or_else(|| UsageError {
            what: format!("unknown harness '{name}' in --target"),
            fix: "tn install --target with claude, codex or cursor, commas between them".to_string(),
        })?;
        if !chosen.contains(&harness) {
            chosen.push(harness);
        }
    }
    Ok(chosen)
}

/// Nothing when `value` is the one value `flag` takes, else a usage error whose fix is that value.
fn only(flag: &str, value: &str, allowed: &str) -> Result<(), UsageError> {
    if value == allowed {
        return Ok(());
    }
    Err(UsageError { what: format!("{flag} {value} is not supported"), fix: format!("tn install {flag} {allowed}") })
}
