// codechi:test zut
mod swift_listing_root {
    use crate::swift_listing_root::swift_listing_root;

    #[test]
    fn only_files_below_swiftpm_test_targets_use_the_target_folder() {
        for (root, file, expected) in [
            ("a", "a/Tests/ShopTests/CartTests.swift", "a/Tests/ShopTests"),
            ("a", "a/Tests/ShopTests/Sub/X.swift", "a/Tests/ShopTests"),
            ("", "Tests/LibTests/Case1.swift", "Tests/LibTests"),
            (".", "Tests/LibTests/Case1.swift", "Tests/LibTests"),
            ("a", "a/Sources/Cart/Cart.swift", "a/Sources/Cart/Cart.swift"),
            ("a", "a/Tests/Loose.swift", "a/Tests/Loose.swift"),
            ("a", "b/Tests/X/Y.swift", "b/Tests/X/Y.swift"),
            ("a", "a/Package.swift", "a/Package.swift"),
        ] {
            assert_eq!(swift_listing_root(root, file), expected, "root={root:?}, file={file}");
        }
    }
}
