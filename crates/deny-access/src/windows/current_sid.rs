use std::process::Command;

use super::run::run;

pub(crate) fn current_sid() -> Result<String, String> {
    let out = run(Command::new("whoami").args(["/user", "/fo", "csv", "/nh"]))?;
    out.trim()
        .rsplit(',')
        .next()
        .map(|field| field.trim().trim_matches('"'))
        .filter(|sid| sid.starts_with("S-"))
        .map(str::to_string)
        .ok_or_else(|| format!("whoami gave no SID: {out}"))
}
