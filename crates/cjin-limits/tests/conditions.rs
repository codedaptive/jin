use cjin_limits::fitting;
#[test]
fn stops_at_first_overflow() {
    assert_eq!(fitting(&[]), 0);
    assert_eq!(fitting(&[0; 61]), 60);
    assert_eq!(fitting(&[100_000, 200_000, 1, 0]), 2);
    assert_eq!(fitting(&[300_001]), 0);
}

#[test]
fn batch_sizes_include_the_last_selection_and_estimate_splits() {
    use cjin_limits::batch_message;
    assert_eq!(batch_message(&[], ""), None);
    for (estimates, batches) in [(vec![1; 61], 2), (vec![1; 121], 3), (vec![1], 1), (vec![160_000; 3], 3)] {
        let line = batch_message(&estimates, "src (1)").unwrap();
        assert!(line.starts_with(&format!("This change needs {} tests, about ", estimates.len())));
        assert!(line.contains(&format!("in {batches} batches of at most 60 tests and 5 min: src (1).")));
    }
}
