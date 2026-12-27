// codechi:test zut
use crate::name_uncollected::name_uncollected;
use cjin_discovery::UncollectedFile;

#[test]
fn name_uncollected_rows() {
    let files = ["t/a.py", "t/b.py"].map(|path| UncollectedFile {
        root: "t".into(), tool: "pytest".into(), path: path.into(), output: "ImportError".into(),
    });
    let a = "Listing t: pytest could not collect t/a.py:\nImportError";
    let b = "Listing t: pytest could not collect t/b.py:\nImportError";
    let stop = Some("1:Listing t: pytest could not collect t/a.py:\nImportError");
    let rows = [
        ("not picked", 1, false, false, vec![], None, vec![a]),
        ("picked", 1, true, false, vec![], stop, vec![]),
        ("already stopped", 1, true, true, vec![], None, vec![a]),
        ("two picked", 2, true, false, vec![], stop, vec![b]),
        ("already named", 1, false, false, vec![a], None, vec![a]),
    ];
    for (name, count, picked, stopped, before, ending, expected) in rows {
        let mut findings = before.into_iter().map(String::from).collect();
        let result = name_uncollected(&files[..count], &|_| picked, stopped, &mut findings);
        assert_eq!(result.as_deref(), ending, "{name}");
        assert_eq!(findings, expected, "{name}");
    }
}
