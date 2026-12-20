mod cause_line {
    use crate::cause_line::cause_line;

    #[test]
    fn removes_transport_prefixes() {
        for (input, expected) in [
            ("plain", "plain"),
            ("4:bound", "bound"),
            ("ting:stop", "stop"),
            ("ting:4:failed", "failed"),
            ("4:ting:failed", "failed"),
        ] {
            assert_eq!(cause_line(input), expected, "{input}");
        }
    }
}
