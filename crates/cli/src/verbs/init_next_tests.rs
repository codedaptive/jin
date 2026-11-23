use super::init_next::init_next;
use crate::seam::{CheckFileOutcome, InitOutcome};

#[test]
fn init_next_names_the_step_after_init() {
    let written = CheckFileOutcome::Written { shapes: vec![checks::Shape::Pytest], ids: vec!["pytest".into()] };
    let no_shape = CheckFileOutcome::NoShape { why: "no build file".into() };
    let tracked = CheckFileOutcome::Kept { tracked: true };
    let untracked = CheckFileOutcome::Kept { tracked: false };
    let rows = [
        (written, true, true, "git add tensile.toml validation/tensile .gitattributes, then: tn checks"),
        (tracked.clone(), true, true, "git add validation/tensile .gitattributes, then: tn checks"),
        (tracked.clone(), false, true, "git add .gitattributes, then: tn checks"),
        (tracked, false, false, "tn checks"),
        (untracked.clone(), true, true, "git add tensile.toml validation/tensile .gitattributes, then: tn checks"),
        (untracked.clone(), false, true, "git add tensile.toml .gitattributes, then: tn checks"),
        (untracked, false, false, "git add tensile.toml, then: tn checks"),
        (no_shape.clone(), true, true, "write tensile.toml by hand"),
        (no_shape, false, false, "write tensile.toml by hand"),
    ];
    for (check_file, made_folder, added_line, expected) in rows {
        let outcome = InitOutcome { check_file, made_folder, added_line };
        assert_eq!(init_next(&outcome), expected, "{outcome:?}");
    }
}
