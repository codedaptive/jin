use super::init_changed::init_changed;
use crate::seam::{CheckFileOutcome, InitOutcome};

#[test]
fn init_changed_lists_what_was_written_in_order() {
    let written = CheckFileOutcome::Written { shapes: vec![checks::Shape::Pytest], ids: vec!["pytest".into()], notes: Vec::new() };
    let no_shape = CheckFileOutcome::NoShape { why: "no build file".into() };
    let rows: [(CheckFileOutcome, bool, bool, &[&str]); 5] = [
        (written.clone(), true, true, &["jin.toml", "validation/jin", ".gitattributes"]),
        (written, false, false, &["jin.toml"]),
        (CheckFileOutcome::Kept { tracked: true }, false, true, &[".gitattributes"]),
        (no_shape, true, false, &["validation/jin"]),
        (CheckFileOutcome::Kept { tracked: true }, false, false, &[]),
    ];
    for (check_file, made_folder, added_line, expected) in rows {
        let outcome = InitOutcome { check_file, made_folder, added_line };
        assert_eq!(init_changed(&outcome), expected, "{outcome:?}");
    }
}
