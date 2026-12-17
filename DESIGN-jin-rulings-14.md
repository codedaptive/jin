# Jin design: rulings 14 (2026-12-16, after Dan trial 1)

Part of the design, after rulings 13. Where they differ, these win. Bob may overturn any.

91. **The selected tests of one test file run in one process** (the Jin 2.0 rule, restored for every runner). A
    test is run alone only when its file's run gave no clear result for it, or the file is listed in
    `[feedback] per_case`. Under `--within`, a file is launched as one run when its stored durations fit the time
    left; a file with no stored durations is launched as one run whenever time remains.
92. **Jin waits for Ting to catch up before refusing.** When Ting says files are pending, Jin asks Ting to catch up
    (`ccting sync`) and asks again, for up to 30 seconds. It refuses (ruling 27) only if Ting is still behind.
93. **The size line counts one set across calls.** The total printed on each call of a bounded proof is the same
    set of tests from the first call to the last; tests spared later are reported as answered, not dropped.
