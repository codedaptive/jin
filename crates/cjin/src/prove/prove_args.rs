//! `prove`'s flags.

/// `--level <word>` (required: the level to prove up to), `--zone <name>` (that zone only), `--plan` (say what would
/// run and why, run and write nothing), `--full --because "<reason>"` (the procedure from the repository node over
/// every zone, or over the one zone `--zone` names, ruling 37), `--base <rev>` (what the change is taken against where a node has no receipt; HEAD when not given)
/// and `--json`.
#[derive(Debug, Clone, Default)]
pub(crate) struct ProveArgs {
    pub plan: bool,
    pub json: bool,
    pub level: String,
    pub zone: Option<String>,
    pub base: Option<String>,
    pub full: bool,
    pub because: Option<String>,
}

impl ProveArgs {
    /// The flags in `args`, or Err naming the one not understood, the value missing, or the flag another needs.
    pub(crate) fn parse(args: &[String]) -> Result<ProveArgs, String> {
        let mut out = ProveArgs::default();
        let mut level = None;
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            match arg.as_str() {
                "--plan" => out.plan = true,
                "--json" => out.json = true,
                "--full" => out.full = true,
                "--level" => level = Some(value(rest.next()).ok_or("--level needs a level, such as --level zut.")?),
                "--zone" => out.zone = Some(value(rest.next()).ok_or("--zone needs a zone of jin.toml, such as --zone store.")?),
                "--base" => out.base = Some(value(rest.next()).ok_or("--base needs a revision, such as --base main.")?),
                "--because" => out.because = Some(value(rest.next()).ok_or("--because needs a reason in quotes.")?),
                other => return Err(format!("prove does not take {other}.")),
            }
        }
        out.level = level.ok_or("prove needs --level <word>, one of jin.toml's levels.")?;
        if out.full != out.because.is_some() {
            return Err("--full needs --because \"<reason>\", and --because goes only with --full.".into());
        }
        Ok(out)
    }
}

fn value(next: Option<&String>) -> Option<String> {
    next.filter(|w| !w.is_empty() && !w.starts_with("--")).cloned()
}
