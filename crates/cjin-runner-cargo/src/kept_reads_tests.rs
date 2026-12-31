// codechi:test zut
use super::{HashSet, KeptReads, Row};

#[test]
fn built_files() {
    let wt = HashSet::from(["src/lib.rs".to_owned(), "tests/it.rs".to_owned()]);
    for (epochs, answers, expected, expected_calls) in [
        ([0, 0], vec![false], [None, None], 1),
        ([0, 0], vec![true], [Some(&wt), Some(&wt)], 1),
        ([0, 1], vec![false, true], [None, Some(&wt)], 2),
    ] {
        let reads = KeptReads::new(vec![
            Row::new("wt", "src/lib.rs", "fixed"),
            Row::new("out", "other.rs", "fixed"),
            Row::new("wt", "tests/it.rs", "fixed"),
        ]);
        let mut calls = 0;
        for (epoch, files) in epochs.into_iter().zip(expected) {
            let actual = reads.built_files(epoch, |_| {
                calls += 1;
                answers[calls - 1]
            });
            assert_eq!(actual, files, "epochs={epochs:?}, answers={answers:?}");
        }
        assert_eq!(calls, expected_calls, "epochs={epochs:?}, answers={answers:?}");
    }
}
