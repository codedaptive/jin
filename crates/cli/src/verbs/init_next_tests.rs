use super::init_next::init_next;
use crate::seam::{CheckFileOutcome, InitOutcome};

#[test]
fn init_next_names_the_step_after_init() {
    let written = CheckFileOutcome::Written { shapes: vec![checks::Shape::Pytest], ids: vec!["pytest".into()], notes: Vec::new() };
    let no_shape = CheckFileOutcome::NoShape { why: "no build file".into() };
    let tracked = CheckFileOutcome::Kept { tracked: true };
    let untracked = CheckFileOutcome::Kept { tracked: false };
    let rows = [
        (written, true, true, "git add jin.toml validation/jin .gitattributes, then: ccjin checks"),
        (tracked.clone(), true, true, "git add validation/jin .gitattributes, then: ccjin checks"),
        (tracked.clone(), false, true, "git add .gitattributes, then: ccjin checks"),
        (tracked, false, false, "ccjin checks"),
        (untracked.clone(), true, true, "git add jin.toml validation/jin .gitattributes, then: ccjin checks"),
        (untracked.clone(), false, true, "git add jin.toml .gitattributes, then: ccjin checks"),
        (untracked, false, false, "git add jin.toml, then: ccjin checks"),
        (no_shape.clone(), true, true, "write jin.toml by hand"),
        (no_shape, false, false, "write jin.toml by hand"),
    ];
    for (check_file, made_folder, added_line, expected) in rows {
        let outcome = InitOutcome { check_file, made_folder, added_line };
        assert_eq!(init_next(&outcome), expected, "{outcome:?}");
    }
}
