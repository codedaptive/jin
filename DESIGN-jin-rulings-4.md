# Jin design: rulings 4 (2026-12-15, after the k4 review)

Part of the design, after rulings 3. Where they differ, these win. Bob may overturn any.

39. **An uncertain reach is checked against what the test was seen to read.** When Ting reaches a test file only
    through edges it marks uncertain, a test of that file that has run before, and whose recorded reads do not
    include the changed file, is not selected. A test with no recorded reads is selected. A reach Ting is sure of
    always selects.
40. **A read of a file in no zone is not a read of another zone.** It is not reported per test.
41. **Opening an older database drops its receipts** and keeps its results. Receipts are rebuilt as work happens.
42. **Only the packages of the selected tests are built.** Nothing builds the workspace.
