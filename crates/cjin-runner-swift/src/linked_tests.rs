use super::linked;

#[test]
fn linked_products() {
    let names = ["tool", "A-B", "A_B", "tool-cli"].map(String::from);
    for (entry, folder, want) in [
        ("tool", false, true),
        ("tool", true, false),
        ("tool-cli", false, true),
        ("A_B", false, true),
        ("SamplePackageTests.xctest", true, true),
        ("SamplePackageTests.product", true, true),
        ("Other", false, false),
        ("tool.o", false, false),
    ] {
        assert_eq!(linked(entry, folder, &names), want, "{entry} folder={folder}");
    }
}
