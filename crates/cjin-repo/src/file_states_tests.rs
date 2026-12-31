use super::FileStates;

macro_rules! code_hash_cases {
    ($($name:ident: ($a:expr, $c:expr, $paths:expr, $expected:expr)),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                let states = FileStates([
                    ("a".to_string(), $a.to_string()),
                    ("b".to_string(), "y".to_string()),
                    ("c".to_string(), $c.to_string()),
                ].into_iter().collect());
                let paths: Vec<String> = $paths.iter().map(|path: &&str| (*path).to_string()).collect();
                assert_eq!(states.code_hash(&paths), $expected);
            }
        )*
    };
}

code_hash_cases! {
    code_hash_all_readable: (
        "x", "-", [""],
        "938fbc10036622392fd65d18a55d15b7e80ee4a3583ca4fadda2d0c1f04efbe4"
    ),
    code_hash_covered_unreadable: (
        "unreadable:", "-", [""],
        "unreadable:76a6b40c832e443b57483997a9c6f38bf2a008adc4b943ccb991cf86f8f6d0eb"
    ),
    code_hash_unreadable_outside_coverage: (
        "x", "unreadable:", ["a", "b"],
        "938fbc10036622392fd65d18a55d15b7e80ee4a3583ca4fadda2d0c1f04efbe4"
    ),
}
