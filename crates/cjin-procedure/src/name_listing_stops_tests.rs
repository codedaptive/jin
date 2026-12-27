// codechi:test zut
use crate::name_listing_stops::name_listing_stops;
use cjin_discovery::{Refused, UncollectedFile};

#[test]
fn name_listing_stops_rows() {
    let a = "Listing a: pytest could not collect a/test.py:\nImportError";
    let c = "Listing c: pytest could not collect c/test.py:\nImportError";
    for (visited, picked, ending, expected) in [
        (["py:a", "py:b", "py:c"], 0, format!("1:{a}"), vec!["broken", c]),
        (["py:a", "py:c", "py:b"], 0, format!("1:{a}"), vec![c, "broken"]),
        (["py:b", "py:a", "py:c"], 0, "1:broken".into(), vec![a, c]),
        (["py:a", "py:b", "py:c"], 1, "1:broken".into(), vec![a, c]),
    ] {
        let mut refused = Refused {
            visited: visited.map(String::from).into(),
            fatal: Some("1:broken".into()),
            fatal_source: Some("py:b".into()),
            messages: vec!["py:b: broken".into()],
            uncollected: ["a", "c"].map(|root| UncollectedFile {
                source: format!("py:{root}"), root: root.into(), tool: "pytest".into(),
                path: format!("{root}/test.py"), output: "ImportError".into(), stranded: vec![],
            }).into(),
            ..Default::default()
        };
        let mut findings = vec![];
        assert_eq!(name_listing_stops(&mut refused, Some(picked), &mut findings), Some(ending), "{visited:?} {picked}");
        assert_eq!(findings, expected, "{visited:?} {picked}");
    }

    for (messages, expected) in [(
        vec!["py:b: broken", "py:z: unvisited"],
        vec!["broken", "py:z: unvisited"],
    )] {
        let mut refused = Refused {
            visited: ["py:a", "py:b", "py:c"].map(String::from).into(),
            fatal: Some("1:broken".into()),
            fatal_source: Some("py:b".into()),
            messages: messages.into_iter().map(String::from).collect(),
            uncollected: vec![UncollectedFile {
                source: "py:a".into(), root: "a".into(), tool: "pytest".into(),
                path: "a/test.py".into(), output: "ImportError".into(), stranded: vec![],
            }],
            ..Default::default()
        };
        let mut findings = vec![];
        assert_eq!(name_listing_stops(&mut refused, Some(0), &mut findings), Some(format!("1:{a}")));
        assert_eq!(findings, expected);
    }
}
