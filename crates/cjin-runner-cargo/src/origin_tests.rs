use super::Origin;
use crate::sources::Sources;
use cjin_rows::Row;
use std::fs;

#[test]
fn write_records_three_lines_and_optional_sources() {
    let dir = tempfile::tempdir().unwrap();
    let rows = Sources::from([("kit@1.0.0".into(), vec![Row::new("wt", "lib.rs", "abc")])]);
    for (sources, suffix) in [
        (None, ""),
        (Some(rows), "{\"kit@1.0.0\":[[\"wt\",\"lib.rs\",\"abc\"]]}\n"),
    ] {
        let origin = Origin { commit: "abc".into(), top: "/a b".into(), target: "/build".into(), sources };
        origin.write(dir.path()).unwrap();
        assert_eq!(fs::read_to_string(dir.path().join(".cjin-origin")).unwrap(), format!("abc\n/a b\n/build\n{suffix}"));
        assert_eq!(Origin::read(dir.path()).unwrap().sources, origin.sources);
    }
}

#[test]
fn read_requires_all_three_fields() {
    let dir = tempfile::tempdir().unwrap();
    assert!(Origin::read(dir.path()).is_none());
    for text in ["abc\n/top\n", "abc\n\n/build\n", "abc\n/top\n/build\n{}\nextra", "abc\n/top\n/build\nextra", "abc\n/top\n/build\n{\"kit@1.0.0\":[[]]}"] {
        fs::write(dir.path().join(".cjin-origin"), text).unwrap();
        assert!(Origin::read(dir.path()).is_none(), "{text:?}");
    }
    fs::write(dir.path().join(".cjin-origin"), "abc\n/top\n/build\n").unwrap();
    let origin = Origin::read(dir.path()).unwrap();
    assert_eq!(origin.commit, "abc");
    assert_eq!(origin.top.to_str(), Some("/top"));
    assert_eq!(origin.target.to_str(), Some("/build"));
    assert_eq!(origin.sources, None);
}
