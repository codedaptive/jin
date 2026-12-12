use super::init_changed::init_changed;
use crate::seam::{CheckFileOutcome, GitattributesLine, InitOutcome};
use GitattributesLine::{Added, Replaced, There};

#[test]
fn init_changed_lists_what_was_written_in_order() {
    let written = CheckFileOutcome::Written { shapes: vec![checks::Shape::Pytest], ids: vec!["pytest".into()], notes: Vec::new() };
    let no_shape = CheckFileOutcome::NoShape { why: "no build file".into() };
    let rows: [(CheckFileOutcome, bool, GitattributesLine, bool, &[&str]); 7] = [
        (written.clone(), true, Added, false, &["jin.toml", "validation/jin", ".gitattributes"]),
        (written, false, There, false, &["jin.toml"]),
        (CheckFileOutcome::Kept { tracked: true }, false, Added, false, &[".gitattributes"]),
        (CheckFileOutcome::Kept { tracked: true }, false, Replaced, false, &[".gitattributes"]),
        (no_shape, true, There, false, &["validation/jin"]),
        (CheckFileOutcome::Kept { tracked: true }, false, There, false, &[]),
        (CheckFileOutcome::Kept { tracked: true }, false, There, true, &[".gitattributes"]),
    ];
    for (check_file, made_folder, gitattributes, run_log_line, expected) in rows {
        let outcome = InitOutcome { check_file, made_folder, gitattributes, run_log_line, ran_in: String::new() };
        assert_eq!(init_changed(&outcome), expected, "{outcome:?}");
    }
}
