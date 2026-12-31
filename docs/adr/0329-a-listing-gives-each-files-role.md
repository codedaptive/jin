# 0329: A listing gives each file's role

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Orc-Jin (#42761, on runners' kept-file-roles half) after #42542, #42561 and
  #42663. Bob may overturn it.

## What changed

- **Rule 15.11:** a listed root also gives, for each file the listing places a test in, its role by rule 3.4: a test
  file, or a product file that holds tests. A file with no placed test has no role. The procedure keeps the roles with
  the listing and reads which files are test files from them, never from a path.
- **Rule 3.11:** a test module in a file of its own is one whatever the file is named; the runner knows it by what
  its build compiled.

## Why

The declaration-line exemption (3.12) and the undeclared-file counts (3.5, 3.10) need to know which files are test
files, and 3.3 says only the runner's listing can say. Core now keeps the roles the runner gives in the kept
listing's note, which is a promise between two zones, so it belongs in section 15. 3.11 named `tests.rs` and
`*_tests.rs` as the usual form, and the cargo runner also knows a module of its own by its compile; the rule's own
test is the module, not the name.

A doc test leaves its file a product file that holds tests (3.4), but the cargo runner places no doc test in a file.
No reader tells a product file that holds tests from a file with no role: neither is a test file. So 3.4 stands and
the runner need not place doc tests for roles. (Replaced by ADR 0337: the cargo runner does place a doc test in its
source file, and `tests-for` gives it, so its file takes its role.)

## What it costs

A reader that later needs to tell the two apart, such as 3.8's line for a test written inside product code, needs the
runner to place doc tests first.
