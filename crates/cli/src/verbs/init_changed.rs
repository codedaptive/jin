//! init_changed: the paths `ccjin init` changed, from the repository's top.
use crate::seam::{CheckFileOutcome, GitattributesLine, InitOutcome};

/// The paths `outcome` changed, in the order jin.toml, validation/jin, .gitattributes; empty when it wrote
/// nothing. The text's `nothing changed` and the JSON's `changed` read it; the `git add` next step extends it with a
/// kept jin.toml git does not track.
pub(crate) fn init_changed(outcome: &InitOutcome) -> Vec<&'static str> {
    let written = matches!(outcome.check_file, CheckFileOutcome::Written { .. });
    let gitattributes = outcome.gitattributes != GitattributesLine::There;
    [(written, "jin.toml"), (outcome.made_folder, "validation/jin"), (gitattributes, ".gitattributes")]
        .into_iter()
        .filter_map(|(changed, path)| changed.then_some(path))
        .collect()
}
