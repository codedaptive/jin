// codechi:test zut
use crate::name_listing_stops::name_listing_stops;
use cjin_discovery::{Refused, UncollectedFile};

#[test]
fn name_listing_stops_rows() {
    let a = "Listing a: pytest could not collect a/test.py:\nImportError";
    let c = "Listing c: pytest could not collect c/test.py:\nImportError";
    for (visited, picked, source, ending, expected) in [
        (["py:a", "py:b", "py:c"], 0, "py:a", format!("1:{a}"), vec!["broken", c]),
        (["py:a", "py:c", "py:b"], 0, "py:a", format!("1:{a}"), vec![c, "broken"]),
        (["py:b", "py:a", "py:c"], 0, "py:b", "1:broken".into(), vec![a, c]),
        (["py:a", "py:b", "py:c"], 1, "py:b", "1:broken".into(), vec![a, c]),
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
        assert_eq!(name_listing_stops(&mut refused, Some(picked), &mut findings), Some((source.into(), ending)), "{visited:?} {picked}");
        assert_eq!(findings, expected, "{visited:?} {picked}");
    }

    let stopped = Some(("py:c".into(), "c listing was stopped".into(), cjin_runner::StopKind::Bound));
    let line = "py:c: c listing was stopped";
    for (fatal, stopped, messages, ending, expected) in [
        ("py:b", None, ["py:b: broken", "py:z: unvisited"], format!("1:{a}"), ["broken", "py:z: unvisited"]),
        ("py:b", stopped.clone(), ["py:b: broken", line], format!("1:{a}"), ["broken", line]),
        ("py:a", stopped, ["py:a: broken", line], "1:broken".into(), [a, line]),
    ] {
        let mut refused = Refused {
            visited: ["py:a", "py:b", "py:c"].map(String::from).into(),
            fatal: Some("1:broken".into()),
            fatal_source: Some(fatal.into()),
            stopped,
            messages: messages.into_iter().map(String::from).collect(),
            uncollected: vec![UncollectedFile {
                source: "py:a".into(), root: "a".into(), tool: "pytest".into(),
                path: "a/test.py".into(), output: "ImportError".into(), stranded: vec![],
            }],
            ..Default::default()
        };
        let mut findings = vec![];
        assert_eq!(name_listing_stops(&mut refused, Some(0), &mut findings), Some(("py:a".into(), ending)), "{messages:?}");
        assert_eq!(findings, expected, "{messages:?}");
    }
}
