//! `prove`'s flags.

/// `--record` (run every test with no outcome, in batches), `--plan` (print what would run, run nothing),
/// `--json`, `--tool-changed --because <reason>` (run tests whose only changes are outside the worktree, in
/// batches) and `--base` (names the changes in messages only).
#[derive(Debug, Clone, Default)]
pub(crate) struct ProveArgs {
    pub record: bool,
    pub plan: bool,
    pub json: bool,
    pub tool_changed: bool,
    pub because: Option<String>,
    pub base: Option<String>,
}

impl ProveArgs {
    /// The flags in `args`, or Err naming the one not understood.
    pub(crate) fn parse(args: &[String]) -> Result<ProveArgs, String> {
        let mut out = ProveArgs::default();
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            match arg.as_str() {
                "--record" => out.record = true,
                "--plan" => out.plan = true,
                "--json" => out.json = true,
                "--tool-changed" => out.tool_changed = true,
                "--because" => out.because = rest.next().cloned(),
                "--base" => out.base = rest.next().cloned(),
                other => return Err(format!("prove does not take {other}.")),
            }
        }
        if out.tool_changed && out.because.as_deref().map_or(true, str::is_empty) {
            return Err("--tool-changed needs --because \"<reason>\".".into());
        }
        Ok(out)
    }

    /// Whether this run is a scheduled batch (recording or an environment change), which has no total cap.
    pub(crate) fn is_batch(&self) -> bool {
        self.record || self.tool_changed
    }
}
