// codechi:test zut
use crate::uncollected_fault::uncollected_fault;
use cjin_runner::{Discovery, ListingError, Uncollected};

#[test]
fn uncollected_fault_names_one_file() {
    let rows = [
        ("no files", vec![], Ok(vec!["r:sample/test_ok.py::test_ok".to_string()])),
        (
            "one file",
            vec![Uncollected { path: "sample/test_broken.py".into(), output: "E   ModuleNotFoundError".into() }],
            Err(ListingError::Pending {
                message: "Listing sample: pytest could not collect sample/test_broken.py:\nE   ModuleNotFoundError".into(),
                stop: None,
                tracer_fault: false,
                tests: vec!["r:sample/test_ok.py::test_ok".into()],
                fault: None,
            }),
        ),
    ];
    for (name, uncollected, expected) in rows {
        let discovery = Discovery { tests: vec!["r:sample/test_ok.py::test_ok".into()], ..Default::default() };
        let actual = uncollected_fault("sample", discovery, uncollected).map(|found| found.tests);
        assert_eq!(actual, expected, "{name}");
    }
}
