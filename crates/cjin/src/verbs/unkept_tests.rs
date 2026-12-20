// codechi:test zut
use super::not_known::NotKnown;
use super::not_known_reason::Reason;
use super::unkept::unkept as subject;
use std::collections::{BTreeMap, BTreeSet};

fn unkept(case: &str) {
    let stored: Vec<_> = [("z", "one", "k1"), ("a", "two", "k2"), ("z", "three", "k3"), ("z", "four", "k4")]
        .into_iter().map(|(f, t, k)| (f.into(), t.into(), k.into())).collect();
    let (one, three, four, kept, expected) = match case {
        "kept" => (Reason::Unplaced, Reason::NoLevel, Reason::Level, vec![("z", "four"), ("a", "two")], vec![]),
        "unreadable" => (Reason::Unplaced, Reason::Unreadable, Reason::Level, vec![("a", "two")], vec![("z", Reason::Unreadable)]),
        "changed" => (Reason::Changed, Reason::Unreadable, Reason::Unplaced, vec![("a", "two")], vec![("z", Reason::Changed)]),
        "unplaced" => (Reason::Level, Reason::NoLevel, Reason::Unplaced, vec![("a", "two")], vec![("z", Reason::Unplaced)]),
        "no_level" => (Reason::Level, Reason::NoLevel, Reason::Level, vec![("a", "two")], vec![("z", Reason::NoLevel)]),
        "level" => (Reason::Level, Reason::Level, Reason::Level, vec![("a", "two")], vec![("z", Reason::Level)]),
        "order" => (Reason::NoLevel, Reason::Unplaced, Reason::Level, vec![], vec![("z", Reason::Unplaced), ("a", Reason::Level)]),
        _ => unreachable!(),
    };
    let causes: BTreeMap<_, _> = [(("z", "one"), one), (("a", "two"), Reason::Level), (("z", "three"), three), (("z", "four"), four)]
        .into_iter().map(|((f, t), r)| ((f.into(), t.into()), r)).collect();
    let kept: BTreeSet<_> = kept.into_iter().map(|(f, t)| (f.into(), t.into())).collect();
    let expected: Vec<_> = expected.into_iter().map(|(path, reason)| NotKnown { path: path.into(), reason }).collect();
    assert_eq!(subject(&stored, &causes, &kept), expected, "{case}");
}

macro_rules! cases {
    ($($name:ident: $case:literal),+ $(,)?) => {$ (
        #[test]
        fn $name() { unkept($case); }
    )+};
}

cases! {
    kept_file_is_absent: "kept",
    unplaced_wins: "unplaced",
    unreadable_wins_over_unplaced: "unreadable",
    changed_wins_over_unreadable: "changed",
    no_level_wins_over_level: "no_level",
    level_only: "level",
    first_appearance_order: "order",
}
