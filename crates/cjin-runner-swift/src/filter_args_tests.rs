// codechi:test zut
use super::filter_args;

#[test]
fn filters_bound_the_number_of_exact_patterns_per_argument() {
    let pattern = |range: std::ops::Range<usize>| {
        let mut expected = String::new();
        for i in range {
            if !expected.is_empty() {
                expected.push('|');
            }
            expected.push_str(&format!(r"^Mod\.T/test{i}$"));
        }
        expected
    };
    for (ids, patterns) in [
        (
            (0..250).map(|i| format!("Mod.T/test{i}")).collect::<Vec<_>>(),
            vec![pattern(0..100), pattern(100..200), pattern(200..250)],
        ),
        (
            vec!["Mod.T/test0".into(), "Mod.T/test1".into()],
            vec![r"^Mod\.T/test0$|^Mod\.T/test1$".into()],
        ),
        (vec!["Mod/one()".into()], vec![r"^Mod/one\(\)".into()]),
        (vec![], vec![]),
    ] {
        let args = filter_args(&ids);
        assert_eq!(args.len(), patterns.len() * 2, "{} ids", ids.len());
        for (pair, expected) in args.chunks_exact(2).zip(patterns) {
            assert_eq!(pair[0], "--filter");
            assert!(pair[1].split('|').count() <= 100);
            assert_eq!(pair[1], expected, "{} ids", ids.len());
        }
    }
}
