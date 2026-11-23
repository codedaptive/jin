//! init_changed: the paths `tn init` changed, as `git add` takes them.
use crate::seam::{CheckFileOutcome, InitOutcome};

/// The paths `outcome` changed, in the order tensile.toml, validation/tensile, .gitattributes; empty when it wrote
/// nothing. The text's `nothing changed` and the JSON's `changed` read it; the `git add` next step extends it with a
/// kept tensile.toml git does not track.
pub(crate) fn init_changed(outcome: &InitOutcome) -> Vec<&'static str> {
    let written = matches!(outcome.check_file, CheckFileOutcome::Written { .. });
    [(written, "tensile.toml"), (outcome.made_folder, "validation/tensile"), (outcome.added_line, ".gitattributes")]
        .into_iter()
        .filter_map(|(changed, path)| changed.then_some(path))
        .collect()
}
