use super::linked;

#[test]
fn linked_products() {
    for (entry, folder, want) in [
        ("tool", false, true),
        ("tool", true, false),
        ("SamplePackageTests.xctest", true, true),
        ("SamplePackageTests.product", true, true),
        ("Other", false, false),
        ("tool.o", false, false),
    ] {
        assert_eq!(linked(entry, folder, "tool", "tool"), want, "{entry} folder={folder}");
    }
    for (entry, folder, want) in [("A_B", false, true), ("A-B", false, true)] {
        assert_eq!(linked(entry, folder, "A-B", "A_B"), want, "{entry}");
    }
}
