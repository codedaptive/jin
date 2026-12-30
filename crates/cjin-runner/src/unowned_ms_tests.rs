macro_rules! unowned_rows {
    ($($name:ident: $wall:expr, $own:expr, $expected:expr;)+) => {$ (
        #[test]
        fn $name() {
            assert_eq!(super::unowned_ms($wall, $own), $expected);
        }
    )+};
}

unowned_rows! {
    unmeasured: Some(30), [None, None], Some(30);
    partial: Some(30), [Some(7), None], Some(23);
    measured: Some(30), [Some(7), Some(4)], Some(19);
    beyond_wall: Some(2), [Some(7), None], Some(0);
    without_wall: None, [Some(7), None], None;
}
