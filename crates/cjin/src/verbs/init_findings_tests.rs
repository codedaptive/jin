// codechi:test zut
#[test]
fn places_init_findings() {
    let mut failures = Vec::new();
    for (case, findings, text, undeclared, expected_text, expected_stderr) in [
        ("plain, no findings", vec![], "report\n", false, "report\n", vec![]),
        ("plain puts each finding first in the report", vec!["a", "b"], "The zone map (jin.toml)\n", false, "finding: a\nfinding: b\nThe zone map (jin.toml)\n", vec![]),
        ("undeclared keeps stdout the script", vec!["a"], "f.py\t# codechi:test zut\n", true, "f.py\t# codechi:test zut\n", vec!["finding: a"]),
        ("undeclared, no findings", vec![], "x\n", true, "x\n", vec![]),
    ] {
        let checked = std::panic::catch_unwind(|| {
            let findings: Vec<String> = findings.into_iter().map(str::to_owned).collect();
            let actual = super::init_findings::init_findings(&findings, text.to_owned(), undeclared);
            assert_eq!(actual, (expected_text.to_owned(), expected_stderr.iter().map(|s| (*s).to_owned()).collect()), "{case}");
        });
        if checked.is_err() { failures.push(case); }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}
