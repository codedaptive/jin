# Jin design: rulings 11 (2026-12-16, after trial 2 and the k11 review)

Part of the design, after rulings 10. Where they differ, these win. Bob may overturn any.

75. **Adding the declaration line is not a change to a test.** A test file whose only difference from the base is
    its `codechi:test` line is not a new or changed test file for selection. Committing declarations selects
    nothing.
76. **A refused `init` writes nothing.** No zones, no runner tables, no levels line.
77. **A test module in its own file is a test file.** A Rust `tests.rs` or `*_tests.rs` mounted from product code
    by `mod` or `#[path]` holds only tests: it needs the declaration like any test file, and with none it is not
    run and gets the exact line to add (ruling 18). Ruling 19's feedback is only for test bodies written inside a
    file that also holds product code.
78. **Tests that cannot be listed are unknown, never absent.** When a root's tests cannot be listed (its build
    fails, the tool is missing), `prove`, `proven` and `--plan` refuse for that root and say why; they never print
    "no test" for it.
79. **What a test is built from is what the compiler read,** and nothing else in the package: a README or an
    unrelated file never makes a result stale.
80. **Reads in a shared file run stay shared.** The tests of one file that ran together share what that run was
    seen to read. This can rerun a test's siblings in its own file and is accepted.
