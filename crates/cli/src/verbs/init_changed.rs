use crate::seam::{CheckFileOutcome, GitattributesLine, InitOutcome};

pub(crate) fn init_changed(outcome: &InitOutcome) -> Vec<&'static str> {
    let written = matches!(outcome.check_file, CheckFileOutcome::Written { .. });
    let gitattributes = outcome.gitattributes != GitattributesLine::There || outcome.run_log_line;
    [(written, "jin.toml"), (outcome.made_folder, "validation/jin"), (gitattributes, ".gitattributes")]
        .into_iter()
        .filter_map(|(changed, path)| changed.then_some(path))
        .collect()
}
