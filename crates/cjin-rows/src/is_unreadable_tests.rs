// codechi:test zut
use crate::is_unreadable;

macro_rules! cases {
    ($($name:ident: ($hash:expr, $expected:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            assert_eq!(is_unreadable($hash), $expected);
        })+
    };
}

cases! {
    token: ("unreadable:123.4", true),
    legacy: ("unreadable:3:17.0", true),
    absent: ("-", false),
    directory: ("d", false),
    blob: ("0123456789abcdef0123456789abcdef01234567", false),
    empty: ("", false),
}
