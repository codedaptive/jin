// codechi:test zut
use super::nothing_to_keep;

macro_rules! nothing_to_keep_rows {
    ($($name:ident: $faulted:expr, $failures:expr, $expected:expr;)+) => {$ (
        #[test]
        fn $name() {
            assert_eq!(nothing_to_keep($faulted, &$failures), $expected);
        }
    )+};
}

nothing_to_keep_rows! {
    faulted_without_failures: true, [None, None], false;
    unfaulted_without_failures: false, [None, None], true;
    unfaulted_with_failure: false, [Some(("fail".into(), "x".into())), None], false;
    faulted_with_failure: true, [Some(("fail".into(), "x".into())), None], false;
}
