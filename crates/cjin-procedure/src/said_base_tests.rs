mod said_base {
    use crate::said_base::said_base;

    #[test]
    fn adds_the_base_only_when_given() {
        for (size, base, plan, expected) in [
            (None, None, false, None),
            (Some("size: 1 test."), None, false, Some("size: 1 test.")),
            (Some("size: 1 test."), Some("base"), false, Some("size: 1 test; base.")),
            (None, Some("base"), false, Some("size: this proof runs no test; base.")),
            (None, Some("base"), true, Some("size: this proof would run no test; base.")),
        ] {
            assert_eq!(said_base(size.map(String::from), base, plan).as_deref(), expected);
        }
    }
}
