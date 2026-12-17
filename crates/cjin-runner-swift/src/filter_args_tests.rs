// codechi:test zut
use super::filter_args;

#[test]
fn filters_bound_the_number_of_exact_patterns_per_argument() {
    for (ids, sizes, starts) in [
        (
            (0..250).map(|i| format!("Mod.T/test{i}")).collect::<Vec<_>>(),
            vec![100, 100, 50],
            vec![r"^Mod\.T/test0$|^Mod\.T/test1$|", r"^Mod\.T/test100$|", r"^Mod\.T/test200$|"],
        ),
        (vec!["Mod/one()".into()], vec![1], vec![r"^Mod/one\(\)"]),
        (vec![], vec![], vec![]),
    ] {
        let args = filter_args(&ids);
        assert_eq!(args.len(), sizes.len() * 2, "{} ids", ids.len());
        for ((pair, size), start) in args.chunks_exact(2).zip(sizes).zip(starts) {
            assert_eq!(pair[0], "--filter");
            assert_eq!(pair[1].split('|').count(), size);
            if size == 1 {
                assert_eq!(pair[1], start);
            } else {
                assert!(pair[1].starts_with(start), "{}", pair[1]);
            }
        }
    }
}
