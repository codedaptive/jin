use crate::{Report, SlowerReason::{StoreUnusable, TingNotReady}};
use std::time::Duration;

#[test]
fn add_slower_path() {
    for (row, second, expected) in [
        ("new", None, vec![(StoreUnusable, 5)]),
        ("later", Some((StoreUnusable, 8)), vec![(StoreUnusable, 5)]),
        ("earlier", Some((StoreUnusable, 2)), vec![(StoreUnusable, 2)]),
        ("distinct", Some((TingNotReady, 1)), vec![(StoreUnusable, 5), (TingNotReady, 1)]),
    ] {
        let mut report = Report::default();
        report.add_slower_path(StoreUnusable, Duration::from_millis(5));
        if let Some((reason, ms)) = second {
            report.add_slower_path(reason, Duration::from_millis(ms));
        }
        let paths: Vec<_> = report.slower_paths.iter().map(|p| (p.reason, p.met.as_millis())).collect();
        assert_eq!(paths, expected, "{row}");
        assert!(report.faults.is_empty(), "{row}");
    }
}
