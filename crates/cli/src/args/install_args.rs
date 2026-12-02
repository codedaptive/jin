use crate::install::Harness;

/// `ccjin install [--no-place] [--target <list>] [--mode skill] [--location local] [-y] [--json]`:
/// `no_place` copies no binary; `targets` are the harnesses `--target` names (`None` when not given); `local` wires
/// the project's folders instead of HOME's; `yes` wires every detected harness without asking; `json` answers with
/// one JSON object and never asks. `--mode skill` is the only mode, so it has no field.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InstallArgs {
    pub no_place: bool,
    pub targets: Option<Vec<Harness>>,
    pub local: bool,
    pub yes: bool,
    pub json: bool,
}
