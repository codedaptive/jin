use super::parse_swift_version;

#[test]
fn reads_the_version_after_swift_version() {
    let rows: &[(&str, &str, Option<&str>)] = &[
        (
            "apple, after the driver's version",
            "swift-driver version: 1.168.6 Apple Swift version 6.4.2 (swiftlang-6.4.2.1.9 clang-2100.4.1.1)\n\
             Target: arm64-apple-macosx14.0\n",
            Some("6.4.2"),
        ),
        ("swift.org", "Swift version 6.0.3 (swift-6.0.3-RELEASE)\nTarget: x86_64-unknown-linux-gnu\n", Some("6.0.3")),
        ("no version line", "Target: arm64-apple-macosx14.0\n", None),
        ("not a number", "Swift version unknown\n", None),
        ("nothing after", "Swift version \n", None),
    ];
    for (label, output, expected) in rows {
        assert_eq!(parse_swift_version(output).as_deref(), *expected, "{label}");
    }
}
