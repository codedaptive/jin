// codechi:test zut
use super::bounded_walk;
use std::time::Duration;

#[test]
fn bounded_walk_resumes_and_stops_at_the_end() {
    for (start, budgets, expected) in [
        (0, &[0][..], &[(1, false, 1)][..]),
        (0, &[0, 0][..], &[(1, false, 1), (2, false, 1)][..]),
        (0, &[0, 100][..], &[(1, false, 1), (5, true, 2)][..]),
        (0, &[100][..], &[(5, true, 3)][..]),
    ] {
        let mut cursor = start;
        let mut results = Vec::new();
        for &budget in budgets {
            let mut batches = 0;
            let done = bounded_walk::<()>(Duration::from_secs(budget), Duration::from_secs(1), 2, || Duration::ZERO, |run| {
                batches += 1;
                run(&mut || {
                    cursor += 1;
                    Ok(cursor == 5)
                })
            }).unwrap();
            results.push((cursor, done, batches));
        }
        assert_eq!(results, expected, "budgets {budgets:?}");
    }
}
