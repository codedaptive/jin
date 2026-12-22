// codechi:test zut
use super::region_statuses;

#[test]
fn region_statuses_rows() {
    for (output, test, expected) in [
        ("test a ... FAILED\nok", 0, vec![(1, "pass")]),
        ("test a ... FAILED\nprintok", 0, vec![(1, "pass")]),
        ("test a ... FAILED\nhelper says\nok\ntest b ... ok", 0, vec![(2, "pass")]),
        ("test a ... FAILED\ntest b ... \nok", 0, vec![]),
        ("test a ... FAILED\ntest b ... \nok", 1, vec![(2, "pass")]),
        ("test a ... \nignored\nFAILED\nok, said the helper", 0, vec![(1, "skipped"), (2, "fail")]),
    ] {
        let lines: Vec<&str> = output.split('\n').collect();
        assert_eq!(region_statuses(&lines, test).collect::<Vec<_>>(), expected, "{output} at {test}");
    }
}
