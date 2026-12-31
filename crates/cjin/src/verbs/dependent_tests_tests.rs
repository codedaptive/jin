// codechi:test zut
use super::dependent_tests::dependent_tests;
use std::collections::BTreeSet;

#[test]
fn dependent_tests_unites_held_tests_and_readers() {
    let mut failed = Vec::new();
    for (label, readers, held, expected) in [
        ("held only", vec![], vec!["h"], vec!["h"]),
        ("readers only", vec!["r"], vec![], vec!["r"]),
        ("reader held appears once", vec!["s", "s"], vec!["s"], vec!["s"]),
        ("nothing", vec![], vec![], vec![]),
    ] {
        let result = std::panic::catch_unwind(|| {
            let held: BTreeSet<String> = held.into_iter().map(str::to_string).collect();
            let expected: BTreeSet<String> = expected.into_iter().map(str::to_string).collect();
            assert_eq!(dependent_tests(readers.into_iter().map(str::to_string), held), expected, "{label}");
        });
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
