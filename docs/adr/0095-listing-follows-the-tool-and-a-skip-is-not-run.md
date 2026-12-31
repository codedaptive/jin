# 0095: The listing follows the tool, and a skip is not run

- **Date:** 2026-12-18
- **Decided by:** Bob, as house rule 3 (`~/dev_docs/code-chi.ai/work/METHOD-no-false-stops-2026-12-18.md`): "Only a
  failing test or a failing build may stop work." Jin's creator named aimodel's faults as false stops under it,
  REQUIRED, with items 1 to 3 as fast fixes first (#11281, Bob 14:3x). Director-Jin asked what happens to errors
  already stored for skips (#11284). Designer-Jin wrote the rules.
- **What was found.** Aimodel (Python, pytest, on omega) could not prove about 30 reviewed folders on Jin 2 from 17
  December (Orc-Aimodel #39471, #39480, #39505, #39517).
  - Jin listed `tests/fixtures/` (historical snapshots loaded by path, such as `pre-distill/train.py`), which
    `tests/conftest.py` keeps out with `collect_ignore`.
  - One module that failed to import made the whole root unlistable, so every zone's proof stopped.
  - A failed listing from another folder answered in this one: "the last listing of py:tests/archive_fixture.py
    failed ... reads lab/refuse_if_training.py, which git does not track".
  - A test that skips when its lab input is absent was stored as the error "the runner did not run exactly one test:
    1 skipped", so it could never prove green.

## What changed

- **Rule 11.1.** A runner lists what its tool collects when run as usual over the runner's roots, and nothing more. A
  file the tool's own configuration keeps out of collection is never listed, even when Jin lists that one file. Under
  pytest that covers `collect_ignore`, `collect_ignore_glob`, `python_files`, `norecursedirs` and `--ignore`.
- **Rule 11.6: one file the tool cannot collect** does not make its root unlistable.
  - The file is named once, with what the tool printed, and the rest of the root is listed and runs.
  - Its node's receipt is partial.
  - When the call would pick the file, its tests cannot be built, and the call ends as for a test in error (exit 1).
    Otherwise it is left out and the exit code does not change.
- **Rule 11.6: a listing answers only where what it read is the same.**
  - A listing Jin keeps, failed or not, answers in a folder only where every file it was seen to read is the same
    there, as a stored result does. Otherwise its root is listed afresh. (Orc-Jin's pick, #11288, in place of a
    first draft that kept no failed listing at all.)
  - A listing that read a file git does not track is used for its own call and never kept, and the file is named.
  - `proven` lists nothing. Where no kept listing answers, it says the root's tests are not known, with no failure
    text, and does not refuse; a node there holds only by a matching receipt (core's pick, #11307).
- **Rule 4.23.** A test the tool reports as skipped did not run. A skip is not a result, so it is never a pass, a
  failure or an error.
  - Each call counts and names the skipped tests.
  - The test counts as one with no result, so its node's receipt is partial.
  - An error an earlier Jin stored only for a skip no longer answers, without `forget`.
- Feedback rows for both rules.

## Why

- **A tool's own configuration says what its tests are.** Rule 3.3 makes a file a test file when the runner lists
  tests in it. A runner that lists past the tool's own ignore list invents test files the team never had. Pytest
  applies `collect_ignore` and `python_files` to the files it finds itself, and a file named on its command line can
  be collected past them. So the rule is about what the tool collects over its roots, whatever way Jin asks.
- **One broken file is that file's problem.** A module that does not import says nothing about the rest of the root.
  When the change reaches it, it is the failing build house rule 3 lets stop work. When it does not, stopping every
  proof in the repository is the false stop the rule forbids.
- **Missing evidence never counts as a pass.** The file's tests are unknown, so its node's receipt is partial and
  never complete.
- **A listing is evidence about what it read.** The store is shared by every folder of a repository on a machine (rule
  12.1). A listing, failed or not, is true wherever what it read is the same, so it answers there and nowhere else,
  as a result does. Aimodel's failure had read a file another folder did not hold, so it would not have answered
  there. Keeping failed listings that still match means a root with one broken file is not collected again on every
  call. A file git does not track has no content Jin keys its evidence by, so a listing that read one is used once
  and never kept.
- **A skip is the test saying it did not run.** Recording it as an error made a test that skips by design an
  everlasting stop. A skip proves nothing either way, which is exactly what a test with no result is. Making the old
  errors stop answering at once spares every team a `forget` per test.
- **Partial, not left out like an ignored test.** An ignored test is outside an unasked proof by design, so a receipt
  is complete without it (rule 6.9). A skipped test was asked for and did not run, so a receipt that called itself
  complete would claim it holds (rule 4.6). Its node's receipt is partial instead, and a full run does not trust it
  (rule 5.7).
- **This replaces a remark in ADR 0086,** which gave "the runners already store a test that was skipped when run as an
  error" as a reason. A skip is no longer stored as an error. ADR 0086's rule stands: an ignored test whose live
  service fails still records an error.

## Answered without a change

- **Pytest markers (item 4).** Jin reads a test's level only from its declaration line (rule 3.2) and never reads a
  tool's markers. A marker that disagrees with the line changes nothing in Jin. Keeping markers in step is a rule about
  form, which under house rule 3 warns and never refuses. That belongs to whoever checks it.
- **A validation group (item 5).** Levels are the words `jin.toml` lists, lowest first (rule 2.6). A repository with a
  validation group lists it above `rit`, as `levels = ["zut", "zit", "rit", "validation"]`, and each such file declares
  `codechi:test validation`. It is a level above the zones, so its tests belong to the repository node (rule 2.7).
  `--level rit` never runs them, and `--level validation` runs them with every level below. A word that is not listed
  is read as no declaration and runs at every level (rule 3.6), so the word must be listed.

## What it costs

- A test that skips under Jin is never proven by Jin. Each call names it, so the team sees it.
- A root whose listing reads an untracked file is listed again on every call until the file is tracked or no longer
  read.
- A module that fails to import, and that no change reaches, stays out of every proof until it is fixed. Each call
  names it.
