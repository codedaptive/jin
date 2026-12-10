use super::init_changed::init_changed;
use crate::seam::{CheckFileOutcome, GitattributesLine, InitOutcome};
use GitattributesLine::{Added, Replaced, There};

#[test]
fn init_changed_lists_what_was_written_in_order() {
    let written = CheckFileOutcome::Written { shapes: vec![checks::Shape::Pytest], ids: vec!["pytest".into()], notes: Vec::new() };
    let no_shape = CheckFileOutcome::NoShape { why: "no build file".into() };
    let rows: [(CheckFileOutcome, bool, GitattributesLine, &[&str]); 6] = [
        (written.clone(), true, Added, &["jin.toml", "validation/jin", ".gitattributes"]),
        (written, false, There, &["jin.toml"]),
        (CheckFileOutcome::Kept { tracked: true }, false, Added, &[".gitattributes"]),
        (CheckFileOutcome::Kept { tracked: true }, false, Replaced, &[".gitattributes"]),
        (no_shape, true, There, &["validation/jin"]),
        (CheckFileOutcome::Kept { tracked: true }, false, There, &[]),
    ];
    for (check_file, made_folder, gitattributes, expected) in rows {
        let outcome = InitOutcome { check_file, made_folder, gitattributes, ran_in: String::new() };
        assert_eq!(init_changed(&outcome), expected, "{outcome:?}");
    }
}
