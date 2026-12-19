// codechi:test zut
use crate::missing_env::missing_env;
use cjin_rows::{session, Row, ENV, UNSET, WT};

macro_rules! cases {
    ($($test:ident: ($name:literal, $kind:expr, $pytest:literal, $expected:expr)),+ $(,)?) => {
        $(#[test]
        fn $test() {
            let names = ["FIRST".to_string(), $name.to_string()];
            let rows = [Row::new(ENV, "FIRST", UNSET), Row::new($kind, $name, UNSET)];
            assert_eq!(missing_env(&names, &rows, $pytest), $expected);
        })+
    };
}

cases! {
    env_carried: ("FEATURE", ENV, false, None),
    read_carried: ("FEATURE", session::READ, false, None),
    lookup_missing_outside_pytest: ("PWD", WT, false, Some("PWD")),
    pytest_lookup_exempt: ("PWD", WT, true, None),
    pytest_other_name_required: ("FEATURE", WT, true, Some("FEATURE")),
}
