// codechi:test validation
//! The k13 review's pytest item, through the `cjin` command.

use super::report::test;
use super::*;

/// A fixture whose teardown raises after the test's own assertion failed.
const BROKEN: &str = "import pytest\n\n\n@pytest.fixture\ndef broken():\n    yield\n    raise RuntimeError('teardown_broke')\n\n\n\
    def test_alone(broken):\n    assert False, 'assertion_kept'\n";

/// k13 review, list two (reports.py): a test whose assertion fails and whose teardown then raises is stored as a
/// failure with the assertion's message, run alone and beside a passing test of its file, and answered so.
#[test]
fn an_assertion_failure_survives_a_teardown_error() {
    let repo = Python.repo();
    repo.write("suite/test_alone.py", BROKEN);
    repo.write("suite/test_pair.py", &format!("{}\n\ndef test_pair():\n    pass\n", BROKEN.replace("test_alone", "test_bad")));
    repo.commit();
    let first = repo.full(1);
    let second = repo.full(1);
    for (report, answered) in [(&first, false), (&second, true)] {
        for id in ["py:suite/test_alone.py::test_alone", "py:suite/test_pair.py::test_bad"] {
            let row = test(report, id);
            assert_eq!(row["outcome"], "fail", "{report}");
            assert_eq!(row["answered"], answered, "{report}");
            let message = row["message"].as_str().unwrap_or_default();
            assert!(message.contains("assertion_kept") && message.contains("teardown_broke"), "{message}");
        }
        assert_eq!(test(report, "py:suite/test_pair.py::test_pair")["outcome"], "pass", "{report}");
    }
}
