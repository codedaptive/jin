use super::*;

#[test]
fn origins() {
    let text = r#"{"commit":"C","manifest":"M","resolved":"R","targets":{"A-B":{"module":"A_B","files":{"wt:a":"1"}}}}"#;
    let record = Record {
        commit: "C".into(), manifest: "M".into(), resolved: "R".into(),
        targets: BTreeMap::from([("A-B".into(), Built { module: "A_B".into(), files: BTreeMap::from([("wt:a".into(), "1".into())]) })]),
    };
    for input in [text, &record.to_json()] {
        assert_eq!(Record::from_json(input).as_ref(), Some(&record));
    }
}
