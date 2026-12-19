// codechi:test zut
use crate::missing_env::missing_env;
use cjin_rows::{session, Row, ENV, UNSET, WT};

macro_rules! cases {
    ($($test:ident: ($name:literal, $kind:expr, $expected:expr)),+ $(,)?) => {
        $(#[test]
        fn $test() {
            let names = ["FIRST".to_string(), $name.to_string()];
            let rows = [Row::new(ENV, "FIRST", UNSET), Row::new($kind, $name, UNSET)];
            assert_eq!(missing_env(&names, &rows), $expected);
        })+
    };
}

cases! {
    env_carried: ("FEATURE", ENV, None),
    read_carried: ("FEATURE", session::READ, None),
    session_lookup_missing: ("SSH_AUTH_SOCK", WT, Some("SSH_AUTH_SOCK")),
    other_name_missing: ("FEATURE", WT, Some("FEATURE")),
}
