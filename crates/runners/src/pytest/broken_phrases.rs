/// pytest's phrases that mean a run said nothing about the code, matched by `find_broken` ignoring case.
pub const BROKEN_PHRASES: &[&str] = &[
    // pytest itself crashed (a plugin or conftest hook raised): every line of its traceback starts with this.
    "INTERNALERROR>",
    // The disk filled: pytest or a test could not write.
    "No space left on device",
    // An option a missing plugin owns (`--cov` without pytest-cov): pytest stopped at its arguments, so the run
    // never reached the code.
    "error: unrecognized arguments",
    // `python -m pytest` with no pytest installed for that interpreter. Python prints the module name unquoted for
    // `-m`; an import failing inside a test prints it quoted (`No module named 'x'`), which is a failed test.
    "No module named pytest",
];
