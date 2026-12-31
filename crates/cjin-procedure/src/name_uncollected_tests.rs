// codechi:test zut
use crate::name_uncollected::name_uncollected;
use cjin_discovery::UncollectedFile;

#[test]
fn name_uncollected_rows() {
    let files = ["t/a.py", "t/b.py"].map(|path| UncollectedFile {
        source: "py:t".into(),
        root: "t".into(), tool: "pytest".into(), path: path.into(), output: "ImportError".into(),
        stranded: vec![],
    });
    let gone = "py:t/a.py::test_a tests src.py, which no longer exists. Delete the test or point it at the new file.";
    let mut stranded = files.clone();
    stranded[0].stranded.push(gone.into());
    let a = "Listing t: pytest could not collect t/a.py:\nImportError";
    let b = "Listing t: pytest could not collect t/b.py:\nImportError";
    let stop = Some("1:Listing t: pytest could not collect t/a.py:\nImportError");
    let rows = [
        ("not picked", &files[..1], false, false, vec![], None, vec![a]),
        ("picked", &files[..1], true, false, vec![], stop, vec![]),
        ("already stopped", &files[..1], true, true, vec![], None, vec![a]),
        ("two picked", &files[..], true, false, vec![], stop, vec![b]),
        ("already named", &files[..1], false, false, vec![a], None, vec![a]),
        ("stranded not picked", &stranded[..], false, false, vec![], None, vec![a, gone, b]),
        ("stranded picked", &stranded[..], true, false, vec![], stop, vec![gone, b]),
    ];
    for (name, listed, picked, stopped, before, ending, expected) in rows {
        let mut findings = before.into_iter().map(String::from).collect();
        let result = name_uncollected(listed, &|_| picked, stopped, &mut findings);
        assert_eq!(result.as_deref(), ending, "{name}");
        assert_eq!(findings, expected, "{name}");
    }
}
