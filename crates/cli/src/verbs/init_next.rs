//! init_next: the next step after `ccjin init`, shared by its text and its JSON.
use super::init_changed::init_changed;
use crate::{path_from_folder, shell_path};
use crate::seam::{CheckFileOutcome, InitOutcome};

/// The next step after `outcome`: with no shape proposed, writing jin.toml by hand; else adding to git the paths
/// it changed, led by a kept jin.toml git does not track (which init did not change, but `ccjin checks` reads only
/// tracked check files), and then `ccjin checks`; else, with nothing to add, `ccjin checks`. Each path `git add`
/// names is written from the folder ccjin ran in (`outcome.ran_in`) as one sh word (`shell_path`), so the step works
/// pasted there.
pub(crate) fn init_next(outcome: &InitOutcome) -> String {
    let mut add = match outcome.check_file {
        CheckFileOutcome::NoShape { .. } => return "write jin.toml by hand".to_string(),
        CheckFileOutcome::Kept { tracked: false } => vec!["jin.toml"],
        _ => Vec::new(),
    };
    add.extend(init_changed(outcome));
    if add.is_empty() {
        return "ccjin checks".to_string();
    }
    format!(
        "git add {}, then: ccjin checks",
        add.iter().map(|path| shell_path(&path_from_folder(path, &outcome.ran_in))).collect::<Vec<_>>().join(" ")
    )
}
