use super::*;

#[test]
fn origins() {
    let text = r#"{"commit":"C","manifest":"M","resolved":"R","targets":{"A-B":{"module":"A_B","files":{"wt:a":"1"}}}}"#;
    let record = Record {
        commit: "C".into(), manifest: "M".into(), resolved: "R".into(),
        products: BTreeMap::new(),
        targets: BTreeMap::from([("A-B".into(), Built { module: "A_B".into(), files: BTreeMap::from([("wt:a".into(), "1".into())]) })]),
    };
    assert_eq!(Record::from_json(text).as_ref(), Some(&record));
    let product = Record {
        products: BTreeMap::from([("tool-cli".into(), vec!["A-B".into()])]),
        ..record.clone()
    };
    for row in [record, product] {
        assert_eq!(Record::from_json(&row.to_json()).as_ref(), Some(&row));
    }
}
