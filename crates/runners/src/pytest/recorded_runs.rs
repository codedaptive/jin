//! Real pytest 9.1.1 output (Python 3.15, `-p no:cacheprovider`), captured in throwaway folders, read by this
//! folder's unit tests. Each name says the run: its test file and the options beside `-p no:cacheprovider`; the
//! exit code pytest gave is in the comment. Test-only data, so past 150 lines: each constant is one whole recorded
//! run, and splitting them across files would only scatter what the six test files share.

/// `test_x` parametrized `(1, 1), (2, 3)` and `test_s` skipped (reason `no`), `-v -rA`; exit 1.
pub(crate) const ROWS_VERBOSE: &str = r#"============================= test session starts ==============================
platform darwin -- Python 3.15.0, pytest-9.1.1, pluggy-1.7.0 -- /opt/homebrew/opt/python@3.15/bin/python3.15
rootdir: /private/tmp/tn-pytest-cap/rows
collecting ... collected 3 items

test_a.py::test_x[1-1] PASSED                                            [ 33%]
test_a.py::test_x[2-3] FAILED                                            [ 66%]
test_a.py::test_s SKIPPED (no)                                           [100%]

=================================== FAILURES ===================================
_________________________________ test_x[2-3] __________________________________

a = 2, b = 3

    @pytest.mark.parametrize("a,b", [(1, 1), (2, 3)])
    def test_x(a, b):
>       assert a == b
E       assert 2 == 3

test_a.py:5: AssertionError
==================================== PASSES ====================================
=========================== short test summary info ============================
PASSED test_a.py::test_x[1-1]
SKIPPED [1] test_a.py:7: no
FAILED test_a.py::test_x[2-3] - assert 2 == 3
==================== 1 failed, 1 passed, 1 skipped in 0.04s ====================
"#;

/// The same run with no options: only the failure is named; exit 1.
pub(crate) const ROWS_DEFAULT: &str = r#"============================= test session starts ==============================
platform darwin -- Python 3.15.0, pytest-9.1.1, pluggy-1.7.0
rootdir: /private/tmp/tn-pytest-cap/rows
collected 3 items

test_a.py .Fs                                                            [100%]

=================================== FAILURES ===================================
_________________________________ test_x[2-3] __________________________________

a = 2, b = 3

    @pytest.mark.parametrize("a,b", [(1, 1), (2, 3)])
    def test_x(a, b):
>       assert a == b
E       assert 2 == 3

test_a.py:5: AssertionError
=========================== short test summary info ============================
FAILED test_a.py::test_x[2-3] - assert 2 == 3
==================== 1 failed, 1 passed, 1 skipped in 0.05s ====================
"#;

/// The same run, `-v -rA --color=yes`: the per-test lines, the summary and the stats line; exit 1.
pub(crate) const ROWS_COLOUR: &str = "test_a.py::test_x[1-1] \x1b[32mPASSED\x1b[0m\x1b[32m                                            [ 33%]\x1b[0m\n\
test_a.py::test_x[2-3] \x1b[31mFAILED\x1b[0m\x1b[31m                                            [ 66%]\x1b[0m\n\
test_a.py::test_s \x1b[33mSKIPPED\x1b[0m (no)\x1b[31m                                           [100%]\x1b[0m\n\
\x1b[32mPASSED\x1b[0m test_a.py::\x1b[1mtest_x[1-1]\x1b[0m\n\
\x1b[33mSKIPPED\x1b[0m [1] test_a.py:7: no\n\
\x1b[31mFAILED\x1b[0m test_a.py::\x1b[1mtest_x[2-3]\x1b[0m - assert 2 == 3\n\
\x1b[31m==================== \x1b[31m\x1b[1m1 failed\x1b[0m, \x1b[32m1 passed\x1b[0m, \x1b[33m1 skipped\x1b[0m\x1b[31m in 0.19s\x1b[0m\x1b[31m ====================\x1b[0m\n";

/// `def test_x(): assert True`, `-v -rA`; exit 0.
pub(crate) const PASS_VERBOSE: &str = r#"============================= test session starts ==============================
platform darwin -- Python 3.15.0, pytest-9.1.1, pluggy-1.7.0 -- /opt/homebrew/opt/python@3.15/bin/python3.15
rootdir: /private/tmp/tn-pytest-cap/pass
collecting ... collected 1 item

test_a.py::test_x PASSED                                                 [100%]

==================================== PASSES ====================================
=========================== short test summary info ============================
PASSED test_a.py::test_x
============================== 1 passed in 0.03s ===============================
"#;

/// The same run, `-q`: the stats line has no `=` padding; exit 0.
pub(crate) const PASS_QUIET: &str = ".                                                                        [100%]
1 passed in 0.03s
";

/// One test, skipped (reason `no`), `-v -rA`; exit 0.
pub(crate) const SKIP_VERBOSE: &str = r#"============================= test session starts ==============================
platform darwin -- Python 3.15.0, pytest-9.1.1, pluggy-1.7.0 -- /opt/homebrew/opt/python@3.15/bin/python3.15
rootdir: /private/tmp/tn-pytest-cap/skip
collecting ... collected 1 item

test_a.py::test_s SKIPPED (no)                                           [100%]

=========================== short test summary info ============================
SKIPPED [1] test_a.py:2: no
============================== 1 skipped in 0.01s ==============================
"#;

/// An empty folder: no test file; exit 5.
pub(crate) const NO_TESTS: &str = r#"============================= test session starts ==============================
platform darwin -- Python 3.15.0, pytest-9.1.1, pluggy-1.7.0
rootdir: /private/tmp/tn-pytest-cap/empty
collected 0 items

============================ no tests ran in 0.02s =============================
"#;

/// One test marked `xfail` that fails, `-v -rA`; exit 0.
pub(crate) const XFAIL_VERBOSE: &str = r#"============================= test session starts ==============================
platform darwin -- Python 3.15.0, pytest-9.1.1, pluggy-1.7.0 -- /opt/homebrew/opt/python@3.15/bin/python3.15
rootdir: /private/tmp/tn-pytest-cap/xfail
collecting ... collected 1 item

test_a.py::test_known XFAIL (known)                                      [100%]

=========================== short test summary info ============================
XFAIL test_a.py::test_known - known
============================== 1 xfailed in 0.03s ==============================
"#;

/// The same run with no options: no test is named, only the count; exit 0.
pub(crate) const XFAIL_DEFAULT: &str = r#"============================= test session starts ==============================
platform darwin -- Python 3.15.0, pytest-9.1.1, pluggy-1.7.0
rootdir: /private/tmp/tn-pytest-cap/xfail
collected 1 item

test_a.py x                                                              [100%]

============================== 1 xfailed in 0.03s ==============================
"#;

/// `test_e` whose fixture raises at setup, `test_ok`, and `test_xp` marked `xfail` that passes, `-v -rA`; exit 1.
pub(crate) const SETUP_ERROR_VERBOSE: &str = r#"============================= test session starts ==============================
platform darwin -- Python 3.15.0, pytest-9.1.1, pluggy-1.7.0 -- /opt/homebrew/opt/python@3.15/bin/python3.15
rootdir: /private/tmp/tn-pytest-cap/err
collecting ... collected 3 items

test_a.py::test_e ERROR                                                  [ 33%]
test_a.py::test_ok PASSED                                                [ 66%]
test_a.py::test_xp XPASS (odd)                                           [100%]

==================================== ERRORS ====================================
___________________________ ERROR at setup of test_e ___________________________

    @pytest.fixture
    def broken():
>       raise RuntimeError("fixture broke")
E       RuntimeError: fixture broke

test_a.py:5: RuntimeError
==================================== PASSES ====================================
=================================== XPASSES ====================================
=========================== short test summary info ============================
PASSED test_a.py::test_ok
XPASS test_a.py::test_xp - odd
ERROR test_a.py::test_e - RuntimeError: fixture broke
==================== 1 passed, 1 xpassed, 1 error in 0.04s =====================
"#;

/// `test_t` whose fixture raises at teardown, after the test passed, `-v -rA`; exit 1.
pub(crate) const TEARDOWN_ERROR_VERBOSE: &str = r#"collecting ... collected 1 item

test_a.py::test_t PASSED                                                 [100%]
test_a.py::test_t ERROR                                                  [100%]

==================================== ERRORS ====================================
_________________________ ERROR at teardown of test_t __________________________

    @pytest.fixture
    def leaky():
        yield
>       raise RuntimeError("teardown broke")
E       RuntimeError: teardown broke

test_a.py:6: RuntimeError
==================================== PASSES ====================================
=========================== short test summary info ============================
PASSED test_a.py::test_t
ERROR test_a.py::test_t - RuntimeError: teardown broke
========================== 1 passed, 1 error in 0.03s ==========================
"#;

/// `test_b.py` imports a module that does not exist, no options; exit 2.
pub(crate) const COLLECTION_ERROR: &str = r#"============================= test session starts ==============================
platform darwin -- Python 3.15.0, pytest-9.1.1, pluggy-1.7.0
rootdir: /private/tmp/tn-pytest-cap/coll
collected 0 items / 1 error

==================================== ERRORS ====================================
__________________________ ERROR collecting test_b.py __________________________
ImportError while importing test module '/private/tmp/tn-pytest-cap/coll/test_b.py'.
Hint: make sure your test modules/packages have valid Python names.
Traceback:
/opt/homebrew/Cellar/python@3.15/3.15.0_1/Frameworks/Python.framework/Versions/3.15/lib/python3.15/importlib/__init__.py:88: in import_module
    return _bootstrap._gcd_import(name[level:], package, level)
           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
test_b.py:1: in <module>
    import tensile_no_such_module
E   ModuleNotFoundError: No module named 'tensile_no_such_module'
=========================== short test summary info ============================
ERROR test_b.py
!!!!!!!!!!!!!!!!!!!! Interrupted: 1 error during collection !!!!!!!!!!!!!!!!!!!!
=============================== 1 error in 0.33s ===============================
"#;

/// `test_b.py` as above, `test_c.py` with a syntax error, and `test_ok.py` that passes,
/// `-v -rA --continue-on-collection-errors` (the frozen importlib frames cut); exit 1.
pub(crate) const COLLECTION_ERRORS_CONTINUED: &str = r#"collecting ... collected 1 item / 2 errors

test_ok.py::test_ok PASSED                                               [100%]

==================================== ERRORS ====================================
__________________________ ERROR collecting test_b.py __________________________
ImportError while importing test module '/private/tmp/tn-pytest-cap/coll2/test_b.py'.
Hint: make sure your test modules/packages have valid Python names.
Traceback:
test_b.py:1: in <module>
    import tensile_no_such_module
E   ModuleNotFoundError: No module named 'tensile_no_such_module'
__________________________ ERROR collecting test_c.py __________________________
/opt/homebrew/Cellar/python@3.15/3.15.0_1/Frameworks/Python.framework/Versions/3.15/lib/python3.15/ast.py:46: in parse
    return compile(source, filename, mode, flags,
E     File "/private/tmp/tn-pytest-cap/coll2/test_c.py", line 1
E       def test_c(:
E                  ^
E   SyntaxError: invalid syntax
==================================== PASSES ====================================
=========================== short test summary info ============================
PASSED test_ok.py::test_ok
ERROR test_b.py
ERROR test_c.py
========================= 1 passed, 2 errors in 0.13s ==========================
"#;

/// A `conftest.py` whose `pytest_collection_modifyitems` raises, no options (the traceback's middle cut); exit 3.
pub(crate) const INTERNAL_ERROR: &str = r#"collected 1 item
INTERNALERROR> Traceback (most recent call last):
INTERNALERROR>   File "/opt/homebrew/lib/python3.15/site-packages/_pytest/main.py", line 330, in wrap_session
INTERNALERROR>     session.exitstatus = doit(config, session) or 0
INTERNALERROR>   File "/private/tmp/tn-pytest-cap/internal/conftest.py", line 2, in pytest_collection_modifyitems
INTERNALERROR>     raise RuntimeError("hook broke")
INTERNALERROR> RuntimeError: hook broke

============================ no tests ran in 0.02s =============================
"#;

/// `test_pass`, `test_fail` (`assert 1 == 2`), `test_skip` skipped (reason `no`) and `test_known` marked `xfail`
/// that fails, `-v` alone: the plain form with the `-v` `report_command` adds (Python 3.15.2; the rootdir was a
/// `mktemp -d` folder, written here as a fixed path); exit 1.
pub(crate) const PLAIN_REPORTED: &str = r#"============================= test session starts ==============================
platform darwin -- Python 3.15.2, pytest-9.1.1, pluggy-1.7.0 -- /opt/homebrew/opt/python@3.15/bin/python3.15
rootdir: /private/tmp/tn-pytest-cap/plain
collecting ... collected 4 items

test_a.py::test_pass PASSED                                              [ 25%]
test_a.py::test_fail FAILED                                              [ 50%]
test_a.py::test_skip SKIPPED (no)                                        [ 75%]
test_a.py::test_known XFAIL                                              [100%]

=================================== FAILURES ===================================
__________________________________ test_fail ___________________________________

    def test_fail():
>       assert 1 == 2
E       assert 1 == 2

test_a.py:9: AssertionError
=========================== short test summary info ============================
FAILED test_a.py::test_fail - assert 1 == 2
============== 1 failed, 1 passed, 1 skipped, 1 xfailed in 0.20s ===============
"#;

/// `test_pass` and `test_known`, the latter marked `xfail` (reason `known`) and failing, `-v` alone (Python 3.15.2;
/// the rootdir was a `mktemp -d` folder, written here as a fixed path); exit 0.
pub(crate) const XFAIL_BESIDE_PASS: &str = r#"============================= test session starts ==============================
platform darwin -- Python 3.15.2, pytest-9.1.1, pluggy-1.7.0 -- /opt/homebrew/opt/python@3.15/bin/python3.15
rootdir: /private/tmp/tn-pytest-cap/xfpass
collecting ... collected 2 items

test_a.py::test_pass PASSED                                              [ 50%]
test_a.py::test_known XFAIL (known)                                      [100%]

========================= 1 passed, 1 xfailed in 0.86s =========================
"#;
