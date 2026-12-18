use crate::code_zones::code_zones;

#[test]
fn own_zone_then_other_shared_zones() {
    let shared = [String::from("s"), String::from("t")];
    for (id, others, expected) in [
        ("a", &shared[..], vec!["a", "s", "t"]),
        ("s", &shared[..], vec!["s", "t"]),
        ("a", &[][..], vec!["a"]),
    ] {
        assert_eq!(code_zones(id, others), expected, "{id}, {others:?}");
    }
}
