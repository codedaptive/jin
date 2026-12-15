//! `prove`'s flags.

/// `--plan` (print what would run, run nothing), `--json`, `--level <word>` (only the test roots of that level)
/// and `--base` (names the changes in messages only).
#[derive(Debug, Clone, Default)]
pub(crate) struct ProveArgs {
    pub plan: bool,
    pub json: bool,
    pub level: Option<String>,
    pub base: Option<String>,
}

impl ProveArgs {
    /// The flags in `args`, or Err naming the one not understood or the value missing.
    pub(crate) fn parse(args: &[String]) -> Result<ProveArgs, String> {
        let mut out = ProveArgs::default();
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            match arg.as_str() {
                "--plan" => out.plan = true,
                "--json" => out.json = true,
                "--level" => {
                    let word = rest.next().filter(|w| !w.is_empty() && !w.starts_with("--"));
                    out.level = Some(word.ok_or("--level needs a level, such as --level zut.")?.clone());
                }
                "--base" => out.base = rest.next().cloned(),
                other => return Err(format!("prove does not take {other}.")),
            }
        }
        Ok(out)
    }
}
