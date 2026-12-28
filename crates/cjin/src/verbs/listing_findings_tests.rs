// codechi:test zut
use super::listing_findings::listing_findings;
use cjin_discovery::{Refused, UncollectedFile};

#[test]
fn listing_findings_names_uncollected_files_then_each_finding_once() {
    let file = UncollectedFile {
        source: "py:t".into(),
        root: "py:t".into(),
        tool: "pytest".into(),
        path: "t/a.py".into(),
        output: "boom".into(),
        stranded: vec![],
    };
    let tracer = "py:a: the tracer could not see python; it ran untraced";
    let mut failures = Vec::new();
    for (case, uncollected, findings, said, expected) in [
        ("nothing", vec![], vec![], vec![], vec![]),
        (
            "an uncollected file",
            vec![file.clone()],
            vec![],
            vec![],
            vec!["Listing py:t: pytest could not collect t/a.py:\nboom"],
        ),
        (
            "a tracer finding named once",
            vec![],
            vec![tracer, tracer],
            vec![],
            vec!["py:a: the tracer could not see python; it ran untraced"],
        ),
        ("a finding already said", vec![], vec![tracer], vec![tracer], vec![]),
        (
            "uncollected lines before findings",
            vec![file],
            vec!["f1", "f2"],
            vec![],
            vec!["Listing py:t: pytest could not collect t/a.py:\nboom", "f1", "f2"],
        ),
    ] {
        let result = std::panic::catch_unwind(|| {
            let refused = Refused {
                uncollected,
                findings: findings.into_iter().map(String::from).collect(),
                ..Default::default()
            };
            let said: Vec<String> = said.into_iter().map(String::from).collect();
            assert_eq!(listing_findings(&refused, &said), expected, "{case}");
        });
        if result.is_err() { failures.push(case); }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}
