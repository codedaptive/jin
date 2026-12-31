// codechi:test zut
use super::swift_version;

#[test]
fn reads_the_first_swift_version() {
    for (text, expected) in [
        (
            "swift-driver version: 1.115 Apple Swift version 6.0.3 (swiftlang-6.0.3.1.10 clang-1600.0.30.1)\nTarget: arm64-apple-macosx15.0\n",
            Some(vec![("swift".into(), "6.0.3 (swiftlang-6.0.3.1.10 clang-1600.0.30.1)".into())]),
        ),
        (
            "Swift version 6.0.3 (swift-6.0.3-RELEASE)\nTarget: x86_64-unknown-linux-gnu\n",
            Some(vec![("swift".into(), "6.0.3 (swift-6.0.3-RELEASE)".into())]),
        ),
        ("error: unknown\n", None),
        ("", None),
        ("Swift version \n", None),
        ("driver\nSwift version  6.1  \nSwift version 6.2\n", Some(vec![("swift".into(), "6.1".into())])),
    ] {
        assert_eq!(swift_version(text), expected, "{text:?}");
    }
}
