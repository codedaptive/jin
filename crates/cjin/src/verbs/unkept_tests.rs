// codechi:test zut
use super::not_known::NotKnown;
use super::not_known_reason::Reason;
use super::unkept::unkept as subject;
use std::collections::BTreeSet;

fn unkept(case: &str) {
    let stored: Vec<_> = [("z", "one", "k1"), ("a", "two", "k2"), ("z", "three", "k3")]
        .into_iter().map(|(f, t, k)| (f.into(), t.into(), k.into())).collect();
    let (placed, kept, expected) = match case {
        "kept" => (vec!["one", "two", "three"], vec![("z", "one"), ("a", "two")], vec![]),
        "level" => (vec!["one", "two", "three"], vec![("a", "two")], vec![("z", Reason::Level)]),
        "unplaced" => (vec!["two"], vec![("a", "two")], vec![("z", Reason::Unplaced)]),
        "mixed" => (vec!["one", "two"], vec![("a", "two")], vec![("z", Reason::Unplaced)]),
        "order" => (vec!["one", "two", "three"], vec![], vec![("z", Reason::Level), ("a", Reason::Level)]),
        _ => unreachable!(),
    };
    let placed: BTreeSet<String> = placed.into_iter().map(String::from).collect();
    let kept: BTreeSet<(String, String)> = kept.into_iter().map(|(f, t)| (f.into(), t.into())).collect();
    let expected: Vec<_> = expected.into_iter().map(|(path, reason)| NotKnown { path: path.into(), reason }).collect();
    assert_eq!(subject(&stored, &placed, &kept), expected, "{case}");
}

macro_rules! cases {
    ($($name:ident: $case:literal),+ $(,)?) => {$ (
        #[test]
        fn $name() { unkept($case); }
    )+};
}

cases! {
    kept_file_is_absent: "kept",
    all_placed_but_excluded: "level",
    no_placement: "unplaced",
    mixed_placement: "mixed",
    first_appearance_order: "order",
}
