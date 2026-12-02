/// `ccjin uninstall [--json]`: `json` answers with one JSON object.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UninstallArgs {
    pub json: bool,
}
