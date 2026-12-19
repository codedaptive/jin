use super::{binary_listings::BinaryListings, listing_names::listing_names};

#[test]
fn unknown_listing_only_loses_its_own_binary() {
    for (ordinary, offending) in [("a: test\nnot a line\n", "not a line"), (": test\n", ": test")] {
        let mut listed = BinaryListings::default();
        let bad = listing_names("bad-harness", ordinary, "");
        let message = bad.as_ref().unwrap_err().clone();
        listed.add("cargo:pkg/test/bad", "pkg/tests/bad.rs".into(), bad);
        listed.add("cargo:pkg/test/good", "pkg/tests/good.rs".into(),
            listing_names("good-harness", "x: test\ny: test\n", "y: test\n"));

        assert_eq!(listed.tests, ["cargo:pkg/test/good::x"], "{ordinary:?}");
        assert_eq!(listed.ignored, ["cargo:pkg/test/good::y"], "{ordinary:?}");
        assert_eq!(listed.uncollected.len(), 1, "{ordinary:?}");
        let unknown = &listed.uncollected[0];
        assert_eq!(unknown.path, "pkg/tests/bad.rs");
        assert_eq!(unknown.output, message);
        assert!(unknown.output.contains("bad-harness"));
        assert!(unknown.output.contains(offending), "{ordinary:?}");
    }
}
