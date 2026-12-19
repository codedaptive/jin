use super::*;

#[test]
fn products() {
    for (name, want) in [("A-B-p.build", true), ("A-B.xctest", true), ("A-B.build", true), ("A_B.swiftmodule", true), ("A_B2.o", false), ("A-B.o", false), ("A_B", false)] {
        assert_eq!(built_for(name, "A-B", "A_B"), want, "{name}");
    }
}
