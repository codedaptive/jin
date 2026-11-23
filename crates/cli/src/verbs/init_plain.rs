//! init_plain: `tn init`'s text answer.
use super::{init_changed::init_changed, init_next::init_next, shape_word::shape_word};
use crate::seam::{CheckFileOutcome, InitOutcome};

/// The text of `outcome`: one line for the check file, one for validation/tensile/, one for the .gitattributes line,
/// `nothing changed` when it wrote nothing, and the `next:` line last.
pub(crate) fn init_plain(outcome: &InitOutcome) -> String {
    let check_file = match &outcome.check_file {
        CheckFileOutcome::Written { shapes, ids } => {
            let shapes: Vec<&str> = shapes.iter().map(|shape| shape_word(*shape)).collect();
            format!("wrote tensile.toml ({}): {}", shapes.join(", "), ids.join(", "))
        }
        CheckFileOutcome::Kept { .. } => "tensile.toml is there already: not changed".to_string(),
        CheckFileOutcome::NoShape { why } => format!("wrote no tensile.toml: {why}"),
    };
    let folder = if outcome.made_folder { "made validation/tensile/" } else { "validation/tensile/ is there already" };
    let line = if outcome.added_line {
        "added validation/tensile/** -diff to .gitattributes"
    } else {
        ".gitattributes has validation/tensile/** -diff already"
    };
    let nothing = if init_changed(outcome).is_empty() { "nothing changed\n" } else { "" };
    format!("{check_file}\n{folder}\n{line}\n{nothing}next: {}\n", init_next(outcome))
}
