//! init_next: the next step after `tn init`, shared by its text and its JSON.
use super::init_changed::init_changed;
use crate::seam::{CheckFileOutcome, InitOutcome};

/// The next step after `outcome`: with no shape proposed, writing tensile.toml by hand; else adding to git the paths
/// it changed, led by a kept tensile.toml git does not track (which init did not change, but `tn checks` reads only
/// tracked check files), and then `tn checks`; else, with nothing to add, `tn checks`.
pub(crate) fn init_next(outcome: &InitOutcome) -> String {
    let mut add = match outcome.check_file {
        CheckFileOutcome::NoShape { .. } => return "write tensile.toml by hand".to_string(),
        CheckFileOutcome::Kept { tracked: false } => vec!["tensile.toml"],
        _ => Vec::new(),
    };
    add.extend(init_changed(outcome));
    if add.is_empty() {
        return "tn checks".to_string();
    }
    format!("git add {}, then: tn checks", add.join(" "))
}
