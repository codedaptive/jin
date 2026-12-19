use super::Origin;
use std::fs;

#[test]
fn write_records_three_lines() {
    let dir = tempfile::tempdir().unwrap();
    let origin = Origin { commit: "abc".into(), top: "/a b".into(), target: "/build".into() };
    origin.write(dir.path()).unwrap();
    assert_eq!(fs::read_to_string(dir.path().join(".cjin-origin")).unwrap(), "abc\n/a b\n/build\n");
}

#[test]
fn read_requires_all_three_fields() {
    let dir = tempfile::tempdir().unwrap();
    assert!(Origin::read(dir.path()).is_none());
    for text in ["abc\n/top\n", "abc\n\n/build\n", "abc\n/top\n/build\nextra"] {
        fs::write(dir.path().join(".cjin-origin"), text).unwrap();
        assert!(Origin::read(dir.path()).is_none(), "{text:?}");
    }
    fs::write(dir.path().join(".cjin-origin"), "abc\n/top\n/build\n").unwrap();
    let origin = Origin::read(dir.path()).unwrap();
    assert_eq!(origin.commit, "abc");
    assert_eq!(origin.top.to_str(), Some("/top"));
    assert_eq!(origin.target.to_str(), Some("/build"));
}
