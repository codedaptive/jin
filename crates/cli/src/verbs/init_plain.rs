//! init_plain: `ccjin init`'s text answer.
use super::{init_changed::init_changed, init_next::init_next, shape_word::shape_word};
use crate::seam::{CheckFileOutcome, GitattributesLine, InitOutcome};

/// The text of `outcome`: one line for the check file, then one `  note: ` line per note on the checks it wrote, in
/// order, one line for validation/jin/, one for the .gitattributes line, `nothing changed` when it wrote nothing, and
/// the `next:` line last.
pub(crate) fn init_plain(outcome: &InitOutcome) -> String {
    let check_file = match &outcome.check_file {
        CheckFileOutcome::Written { shapes, ids, notes } => {
            let shapes: Vec<&str> = shapes.iter().map(|shape| shape_word(*shape)).collect();
            let notes: String = notes.iter().map(|note| format!("\n  note: {note}")).collect();
            format!("wrote jin.toml ({}): {}{notes}", shapes.join(", "), ids.join(", "))
        }
        CheckFileOutcome::Kept { .. } => "jin.toml is there already: not changed".to_string(),
        CheckFileOutcome::NoShape { why } => format!("wrote no jin.toml: {why}"),
    };
    let folder = if outcome.made_folder { "made validation/jin/" } else { "validation/jin/ is there already" };
    let line = match outcome.gitattributes {
        GitattributesLine::Added => "added validation/jin/** -diff merge=binary to .gitattributes",
        GitattributesLine::Replaced => {
            "replaced validation/jin/** -diff with validation/jin/** -diff merge=binary in .gitattributes"
        }
        GitattributesLine::There => ".gitattributes has validation/jin/** -diff merge=binary already",
    };
    let nothing = if init_changed(outcome).is_empty() { "nothing changed\n" } else { "" };
    format!("{check_file}\n{folder}\n{line}\n{nothing}next: {}\n", init_next(outcome))
}
