// codechi:test zut
use crate::not_left_out;

#[test]
fn not_left_out_rows() {
    for (names, left_out, expected) in [
        (vec!["a.rs", "b.rs"], vec![], vec!["a.rs", "b.rs"]),
        (vec!["gen/a.rs", "gen/sub/b.rs", "general/a.rs"], vec!["gen"], vec!["general/a.rs"]),
        (vec!["a.rs", "b.rs"], vec!["a.rs"], vec!["b.rs"]),
        (vec!["b.rs", "a.rs", "b.rs", "a.rs"], vec![], vec!["b.rs", "a.rs"]),
        (vec!["gen/a.rs", "b.rs"], vec!["gen", "b.rs"], vec![]),
    ] {
        let names: Vec<_> = names.into_iter().map(String::from).collect();
        let left_out = left_out.into_iter().map(String::from).collect();
        assert_eq!(not_left_out(&names, &left_out), expected, "{names:?}, {left_out:?}");
    }
}
