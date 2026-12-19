use super::*;

#[test]
fn names() {
    let mut names = std::collections::HashSet::new();
    for (path, name) in [
        ("", "+t"),
        ("_top", "_top"),
        ("sample", "sample"),
        ("a/b/c", "a+sb+sc"),
        ("a+b", "a++b"),
        ("50%/x", "50+p+sx"),
        ("apps/Mootx01-App", "apps+sMootx01-App"),
        ("+t", "++t"),
        ("a/b", "a+sb"),
        ("a+sb", "a++sb"),
        ("a++b", "a++++b"),
        ("a%b", "a+pb"),
        ("a+pb", "a++pb"),
    ] {
        let actual = package_name(path);
        assert_eq!(actual, name, "root {path:?}");
        assert!(!actual.contains(['%', '/']), "root {path:?}: {actual:?}");
        assert!(names.insert(actual), "duplicate name for root {path:?}");
    }
}
