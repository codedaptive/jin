# Jin design: rulings 10 (2026-12-15, after trial 2 and the k10 review)

Part of the design, after rulings 9. Where they differ, these win. Bob may overturn any.

70. **`init` is bounded by the size of the repository, not multiplied by it.** It asks Ting in batches (many files
    in one call), never one call per test file. On a repository of several thousand test files it finishes in
    minutes, prints a line of progress at least every 30 seconds, and says at the start how many files it will
    measure. `init --undeclared` builds nothing it does not need in order to list tests.
71. **`init` writes the runner tables it can detect** (a Cargo workspace, a Python project, a Swift package) when it
    creates `jin.toml`, and never changes runner tables that exist.
72. **Under `--within`, a test file whose stored durations add up to more than the time left is held back,** and the
    call exits 5; unless it would be the first launch of the call, in which case it is launched, so that every call
    makes progress.
73. **A failure a tool reported is never lost.** Whatever happens after a test's failure is reported (the rest of
    its group is unclear, a retry is stopped by the bound, a later test times out), that failure is stored against
    that test.
74. **A complete receipt means every listed test of the node at that level holds.** Undeclared tests that were left
    out make the receipt partial, and the output says how many.
