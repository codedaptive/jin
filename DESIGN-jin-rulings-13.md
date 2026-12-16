# Jin design: rulings 13 (2026-12-16, after trial 4 and the k14 review)

Part of the design, after rulings 12. Where they differ, these win. Bob may overturn any.

86. **No size of repository breaks Jin.** No query, command line or message grows with the number of paths, tests
    or zones in a way that can fail. Every list handed to the database or to another program is sent in bounded
    batches or as a table. The acceptance suite holds a case with a zone of 2,000 paths and a selection of 2,000
    test files.
87. **A stopped test leaves nothing running.** When Jin stops a test, for its own limit or for `--within`, every
    process that test started is ended before Jin exits, whatever tool started it.
88. **A call under `--within` either makes progress or says truthfully why not.** Tests that finished are saved
    before the call ends. A call never reports "nothing was launched" when something was. A test that cannot
    finish inside its own limit is stored as that test's error (ruling 52), so the next call does not launch it
    again. The bound may be overrun only by the time it takes to end what is running.
89. **A test Ting cannot place can still be declared and run** (completes ruling 81). `init --undeclared` gives the
    line for the file the test tool builds it from when that file is known from the build, and otherwise says
    plainly that the test will be left out until Ting's index places it, naming the Ting command that shows the
    gap. A hand-declared file whose tests the runner lists under its target is never refused as holding no tests.
90. **`init` writes a folder, not its files.** When every file of a folder goes to the same zone, the map names the
    folder. The split example never separates code from the tests placed with it.
