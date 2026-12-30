use crate::{late_reports, Ran};

#[test]
fn late_reports_names_the_run_and_every_test_left_without_claiming_a_file_changed() {
    for (ran, expected) in [
        (Ran::Test { id: "py:t", tests_left: &["py:t".into(), "py:u".into()] },
            "the system’s reports of changes during py:t came late (past 5 seconds); not kept, left to run: py:t, py:u."),
        (Ran::Listing { root: "a", tests_left: &["rs:a::one".into(), "rs:a::two".into()] },
            "the system’s reports of changes during Listing a came late (past 5 seconds); not kept, left to run: rs:a::one, rs:a::two."),
        (Ran::Listing { root: "b", tests_left: &[] },
            "the system’s reports of changes during Listing b came late (past 5 seconds); not kept, how many tests are left is not yet known."),
    ] {
        assert_eq!(late_reports(ran), expected, "{ran:?}");
    }
}
