// codechi:test zut
use crate::collection::collection;
use crate::failed::Failed;
use cjin_runner::Uncollected;

#[test]
fn collection_parses_pytest_output() {
    let error = "ImportError while importing test module ...\nE   ModuleNotFoundError: No module named 'no_such_module_xyz'";
    let broken = || Uncollected { path: "sample/test_broken.py".into(), output: error.into(), unreadable: false };
    let clean = "pytest noise\nCJIN_NODE sample/test_ok.py::test_ok\nCJIN_COUNT 1\n1 test collected\n";
    let one = concat!(
        "pytest noise\nCJIN_NODE sample/test_ok.py::test_ok\n",
        "CJIN_UNCOLLECTED {\"path\": \"sample/test_broken.py\", \"output\": \"ImportError while importing test module ...\\nE   ModuleNotFoundError: No module named 'no_such_module_xyz'\"}\n",
        "CJIN_COUNT 1\n1 error\n"
    );
    let twice = concat!(
        "CJIN_NODE sample/test_ok.py::test_ok\n",
        "CJIN_UNCOLLECTED {\"path\": \"sample/test_broken.py\", \"output\": \"ImportError while importing test module ...\\nE   ModuleNotFoundError: No module named 'no_such_module_xyz'\"}\n",
        "CJIN_UNCOLLECTED {\"path\": \"sample/test_broken.py\", \"output\": \"later error\"}\n",
        "CJIN_COUNT 1\n"
    );
    let rows = [
        ("clean", clean, Some(0), Ok((vec!["sample/test_ok.py::test_ok"], vec![]))),
        ("broken", one, Some(2), Ok((vec!["sample/test_ok.py::test_ok"], vec![broken()]))),
        ("duplicate", twice, Some(2), Ok((vec!["sample/test_ok.py::test_ok"], vec![broken()]))),
        ("exit 2 without broken", clean, Some(2), Err(Failed::Exit)),
        ("exit 4", clean, Some(4), Err(Failed::Exit)),
        ("count mismatch", "CJIN_NODE sample/test_ok.py::test_ok\nCJIN_COUNT 2\n", Some(0), Err(Failed::Incomplete)),
        ("bad json", "CJIN_UNCOLLECTED not-json\nCJIN_COUNT 0\n", Some(0), Err(Failed::Incomplete)),
    ];
    for (name, output, code, expected) in rows {
        let actual = collection(output, code).map(|found| (found.nodes, found.uncollected));
        let expected = expected.map(|(nodes, uncollected)| (nodes.into_iter().map(String::from).collect::<Vec<_>>(), uncollected));
        assert_eq!(actual, expected, "{name}");
    }
}
