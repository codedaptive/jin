mod said_base {
    use crate::said_base::said_base;

    #[test]
    fn adds_the_base_only_when_given() {
        for (size, base, plan, expected) in [
            (None, None, false, None),
            (Some("size: 1 test."), None, false, Some("size: 1 test.")),
            (Some("size: 1 test."), Some("base"), false, Some("size: 1 test; base.")),
            (None, Some("base"), false, Some("size: how many tests this proof runs is not yet known; base.")),
            (None, Some("base"), true, Some("size: how many tests this proof would run is not yet known; base.")),
        ] {
            assert_eq!(said_base(size.map(String::from), base, plan).as_deref(), expected);
        }
    }
}
