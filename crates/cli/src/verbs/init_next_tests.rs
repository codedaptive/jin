use super::init_next::init_next;
use crate::seam::{CheckFileOutcome, GitattributesLine::{Added, Replaced, There}, InitOutcome};

#[test]
fn init_next_names_the_step_after_init() {
    let written = CheckFileOutcome::Written { shapes: vec![checks::Shape::Pytest], ids: vec!["pytest".into()], notes: Vec::new() };
    let no_shape = CheckFileOutcome::NoShape { why: "no build file".into() };
    let tracked = CheckFileOutcome::Kept { tracked: true };
    let untracked = CheckFileOutcome::Kept { tracked: false };
    let rows = [
        (written, true, Added, "git add jin.toml validation/jin .gitattributes, then: ccjin checks"),
        (tracked.clone(), true, Added, "git add validation/jin .gitattributes, then: ccjin checks"),
        (tracked.clone(), false, Added, "git add .gitattributes, then: ccjin checks"),
        (tracked.clone(), false, Replaced, "git add .gitattributes, then: ccjin checks"),
        (tracked, false, There, "ccjin checks"),
        (untracked.clone(), true, Added, "git add jin.toml validation/jin .gitattributes, then: ccjin checks"),
        (untracked.clone(), false, Replaced, "git add jin.toml .gitattributes, then: ccjin checks"),
        (untracked, false, There, "git add jin.toml, then: ccjin checks"),
        (no_shape.clone(), true, Added, "write jin.toml by hand"),
        (no_shape, false, There, "write jin.toml by hand"),
    ];
    for (check_file, made_folder, gitattributes, expected) in rows {
        let outcome = InitOutcome { check_file, made_folder, gitattributes };
        assert_eq!(init_next(&outcome), expected, "{outcome:?}");
    }
}
