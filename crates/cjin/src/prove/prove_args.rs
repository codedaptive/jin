//! `prove`'s flags.

/// `--level <word>` (required: the level to prove up to), `--zone <name>` (that zone only), `--plan` (say what would
/// run and why, run and write nothing), `--full --because "<reason>"` (the procedure from the repository node over
/// every zone, or over the one zone `--zone` names, ruling 37), `--base <rev>` (what the change is taken against where a
/// node has no receipt; the merge-base with the upstream branch, or HEAD, when not given, ruling 66), `--within <time>` (the caller's bound on this invocation, counted from its
/// start, ruling 61), `--jobs <n>` (test files run at once, default 1, ruling 50) and `--json`. `words` are the
/// arguments as given, for the command that repeats the call.
#[derive(Debug, Clone, Default)]
pub(crate) struct ProveArgs {
    pub plan: bool,
    pub json: bool,
    pub level: String,
    pub zone: Option<String>,
    pub base: Option<String>,
    pub full: bool,
    pub because: Option<String>,
    pub within: Option<std::time::Duration>,
    pub jobs: usize,
    pub words: Vec<String>,
}

impl ProveArgs {
    /// The flags in `args`, or Err naming the one not understood, the value missing, or the flag another needs.
    pub(crate) fn parse(args: &[String]) -> Result<ProveArgs, String> {
        let mut out = ProveArgs { jobs: 1, words: args.to_vec(), ..ProveArgs::default() };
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
                "--within" => {
                    let text = value(rest.next()).ok_or("--within needs a time, such as --within 150s.")?;
                    out.within = Some(duration(&text).ok_or_else(|| format!("--within takes a time such as 150s, 10m or 1h30m, not {text}."))?);
                }
                "--jobs" => {
                    let text = value(rest.next()).ok_or("--jobs needs a number of test files to run at once, such as --jobs 4.")?;
                    out.jobs = text.parse().ok().filter(|n| *n >= 1).ok_or_else(|| format!("--jobs takes a whole number from 1 up, not {text}."))?;
                }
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

/// `text` as a time: whole numbers each followed by `h`, `m` or `s` (`150s`, `10m`, `1h30m`); a bare number is seconds.
/// None for anything else, or for no time at all.
pub(crate) fn duration(text: &str) -> Option<std::time::Duration> {
    let mut seconds = 0u64;
    let mut digits = String::new();
    for c in text.chars() {
        match c {
            '0'..='9' => digits.push(c),
            'h' | 'm' | 's' if !digits.is_empty() => {
                let n: u64 = digits.parse().ok()?;
                seconds += n * match c { 'h' => 3600, 'm' => 60, _ => 1 };
                digits.clear();
            }
            _ => return None,
        }
    }
    if !digits.is_empty() {
        seconds += digits.parse::<u64>().ok()?;
    }
    (seconds > 0).then(|| std::time::Duration::from_secs(seconds))
}
