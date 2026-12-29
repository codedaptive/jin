// codechi:test zut
use super::compiler_tool;

macro_rules! compiler_tool_rows {
    ($($name:ident: $input:expr, $expected:expr;)+) => {$ (
        #[test]
        fn $name() { compiler_tool_recognizes_protected_compilers($input, $expected); }
    )+};
}

compiler_tool_rows! {
    protected_xcrun: "/usr/bin/xcrun (Protected)", Some("/usr/bin/xcrun");
    plain_xcrun: "/usr/bin/xcrun", None;
    protected_cat: "/x/cat (Protected)", None;
    protected_cc: "cc (Protected)", Some("cc");
}

fn compiler_tool_recognizes_protected_compilers(input: &str, expected: Option<&str>) {
    assert_eq!(compiler_tool(input), expected, "{input}");
}
