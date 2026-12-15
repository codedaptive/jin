# Jin design: rulings 3 (2026-12-15, after the k3 review)

Part of the design, after rulings 2. Where they differ, these win. Bob may overturn any.

19. (replaces ruling 19; Bob) **A test written inside a product file runs.** Jin never refuses a code layout. Such
    a test is a test of the lowest level, of its own file. Each run that includes one prints one line per file:
    what it costs (an edit to the test changes the product file, so every result that reaches that file goes stale)
    and the fix (move the test body to a sibling test file that declares its level; in Rust,
    `#[cfg(test)] mod tests;` with the body in `tests.rs`, which keeps access to private items). This is feedback
    and never changes the exit code.
29. **The standard our own repositories follow:** tests live in their own files, each declaring its level. The Rust
    project enforces the same on its compiler (its `tidy` check `unit_tests`). Holding a repository to it is a lint
    rule, not Jin's.
30. **Scope comes first.** A run at level L considers only the tests that belong to a zone the change touches, at
    levels up to L, and the repository node's tests when L is above the zones. Whatever Ting reaches outside that
    is ignored: not run, not refused, not read. Declaration checks, receipt reads and outside-file hashes happen
    only inside the scope.
31. **A file is a test file when the runner lists tests in it.** Ting's guess from a file's path never makes one,
    and no product file is renamed to satisfy a tool. "Undeclared" (ruling 18) means: the runner lists tests in
    the file, it is not a product file (ruling 19), and it carries no declaration.
32. **Ting's reach alone makes a result stale.** A stored result answers for a test Ting reaches from a changed
    file only when it was recorded at the current content of every changed file that reaches it. What the test was
    seen to read cannot overrule that. The same code and the same failure is still never run again.
33. **Ting reaches test files; recorded reads select tests.** Every test of a test file Ting reaches is selected. A
    test selected only by its recorded reads is run by its own id, and the other tests of its file are left alone.
34. **A receipt says what it stands for:** every test of its node at that level (complete), or only the tests that
    have results. A full run trusts only a complete receipt. A selected test for which the runner gives no result
    is an error, never a pass. A level with no tests holds, and the output says so.
35. **A failure, error or dispute recorded for a test removes every receipt that stood on it,** at its node and
    above, in the same database transaction.
36. **A declared level that is not in `levels`** is refused, naming the file and the listed words.
37. **`--full --zone <name>` is allowed:** a person may ask for everything in one zone.
38. **`--plan` and `proven` write and create nothing:** no database, no folder, no tool link, no build.
