use crate::install::Harness;

/// `tn install [--no-place] [--short-name] [--target <list>] [--mode skill] [--location local] [-y] [--json]`:
/// `no_place` copies no binary; `short_name` links `tn` even when another tn is on PATH; `targets` are the harnesses
/// `--target` names (`None` when not given); `local` wires the project's folders instead of HOME's; `yes` wires every
/// detected harness without asking; `json` answers with one JSON object and never asks. `--mode skill` is the only
/// mode, so it has no field.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InstallArgs {
    pub no_place: bool,
    pub short_name: bool,
    pub targets: Option<Vec<Harness>>,
    pub local: bool,
    pub yes: bool,
    pub json: bool,
}
