// codechi:test zut
use super::{unit_record::UnitRecord, unit_trace::Trace, Row};

#[test]
fn read() {
    let dir = tempfile::tempdir().unwrap();
    let image = dir.path().join("libfoo.rlib");
    let path = dir.path().join("libfoo.rlib.cjin-unit");
    let record = UnitRecord {
        unit: "foo".into(), artifact: "blob".into(), trace: Trace::Traced,
        rows: vec![Row::new("wt", "src/lib.rs", "abc")],
        readers: [("src/lib.rs".into(), "foo".into())].into(),
    };
    for (case, unit, artifact, expected) in [
        ("missing", "foo", "blob", None),
        ("damaged", "foo", "blob", None),
        ("other artifact", "foo", "different", None),
        ("other unit", "bar", "blob", None),
        ("matching", "foo", "blob", Some(&record)),
    ] {
        match case {
            "missing" => (),
            "damaged" => std::fs::write(&path, br#"{"unit":"foo","artifact":"blob","trace":"traced","rows":[["wt","src/lib.rs"]],"readers":{}}"#).unwrap(),
            _ => record.write(&image).unwrap(),
        }
        assert_eq!(UnitRecord::read(&image, unit, artifact).as_ref(), expected, "{case}");
    }
}
