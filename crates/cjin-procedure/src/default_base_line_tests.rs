mod default_base_line {
    use crate::DefaultBase::{ForkPoint, Head};

    #[test]
    fn names_the_base_and_the_override() {
        for (base, line) in [
            (ForkPoint("abc123".into()), "no upstream: taken against the fork point from develop (abc123); give --base <rev> to take another"),
            (Head, "no upstream and no develop: taken against HEAD; give --base <rev> to prove committed work"),
        ] {
            assert_eq!(base.line(), line);
        }
    }
}
