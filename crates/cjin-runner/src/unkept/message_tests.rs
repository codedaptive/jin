use crate::Unkept;
use cjin_rows::Ran;

#[test]
fn message_words_each_reason_for_tests_and_listings() {
    let left = ["a".to_owned(), "c".to_owned()];
    let changed = Unkept::Changed("first.rs".into());
    let late = Unkept::LateReports;
    let mut failed = Vec::new();
    for (label, reason, ran, expected) in [
        ("changed during a test", &changed, Ran::Test { id: "a", tests_left: &left },
            "first.rs changed while a ran; tests left: a, c (2)."),
        ("changed during a listing", &changed, Ran::Listing { root: "b", tests_left: &[] },
            "first.rs changed while b's listing was built; b is not listed, and how many tests are left is not yet known."),
        ("late reports for a test", &late, Ran::Test { id: "a", tests_left: &left },
            "the system’s reports of changes during a came late (past 5 seconds); not kept, left to run: a, c."),
        ("late reports for a listing", &late, Ran::Listing { root: "b", tests_left: &[] },
            "the system’s reports of changes during Listing b came late (past 5 seconds); not kept, how many tests are left is not yet known."),
    ] {
        let actual = reason.message(ran);
        if actual != expected {
            failed.push((label, actual));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn lost_reports_name_every_test_left_without_naming_a_file() {
    let left = ["test_alpha".into(), "test_beta".into()];
    for ran in [
        Ran::Test { id: "sentinel.py::test_run", tests_left: &left },
        Ran::Listing { root: "sentinel-root", tests_left: &left },
    ] {
        let message = Unkept::Lost.message(ran);
        for token in ["system lost reports", "changes during the run", "left", "test_alpha", "test_beta"] {
            assert!(message.contains(token), "{ran:?}: missing {token} in {message}");
        }
        assert!(!message.contains("sentinel"), "{ran:?}: {message}");
    }
}
