// codechi:test zut
use crate::{BoundLeft, Report};

type Call = (&'static [&'static str], &'static [&'static str]);

fn owned(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|id| String::from(*id)).collect()
}

#[test]
fn add_bound_left() {
    let rows: [(&str, &[Call], BoundLeft); 4] = [
        ("an empty call leaves the default", &[(&[], &[])], BoundLeft::default()),
        (
            "the order given is kept",
            &[(&["b", "a"], &["t2", "t1"])],
            BoundLeft { roots: owned(&["b", "a"]), tests: owned(&["t2", "t1"]) },
        ),
        (
            "an id repeated within one call is kept once",
            &[(&["b", "a", "b"], &["t2", "t1", "t2"])],
            BoundLeft { roots: owned(&["b", "a"]), tests: owned(&["t2", "t1"]) },
        ),
        (
            "a second call adds only new ids, after the earlier ones",
            &[(&["b"], &["t2"]), (&["a", "b"], &["t1", "t2"])],
            BoundLeft { roots: owned(&["b", "a"]), tests: owned(&["t2", "t1"]) },
        ),
    ];
    for (row, calls, expected) in rows {
        let mut report = Report::default();
        for (roots, tests) in calls {
            report.add_bound_left(&owned(roots), owned(tests));
        }
        assert_eq!(report.bound_left, expected, "{row}");
    }
}
