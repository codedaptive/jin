# Jin design: rulings 9 (2026-12-15, after trial 1 and the k9 review)

Part of the design, after rulings 8. Where they differ, these win. Bob may overturn any.

61. **`--within` stops new work, it does not cut running tests.** After the bound has passed Jin launches no
    test file. A file already running finishes under its own per-test limits. Listing, Ting calls and builds are
    stopped at the bound, with every process they started. A file with no stored durations is launched whenever
    time remains; Jin does not assume 30 seconds for each of its tests. (Replaces the launch rule of ruling 49.)
62. **`init` advises a merge only when two zones use each other in both directions:** they cannot be tested apart.
    Use in one direction is ordinary layering; there `init` names the test files and gives the two fixes: declare
    the test at a higher level, or test through a stand-in. Every advised merge states the size of the zone it
    would make, and a merge that would put more than a third of the repository's files in one zone carries a
    warning in the same line.
63. **The level `init` proposes for a test file** comes from what it was measured to use: one source file of its
    own zone, the lowest level; several source files of its own zone, the zone level; another zone, a level above
    the zones. When `jin.toml` lists no `levels`, `init` writes `levels = ["zut", "zit", "rit"]`; every other verb
    refuses a `jin.toml` with no `levels` and prints that line.
64. **`init --undeclared` lists only files in which a runner lists tests** (ruling 31): never a helper, a fixture,
    a `conftest.py` or a file whose comment form Jin does not know. When a runner's listing is incomplete, `init`
    refuses and says which listing; it never falls back to guessing from file names.
65. **`init` never changes a map that exists** (ruling 46 stands). Ruling 56's placement of test files applies when
    `init` drafts a map; against an existing map it prints the paths to add, one per line, and changes nothing.
66. **Small answers.** "The zone it was run in" means the zones the change touches, or the one named by `--zone`;
    never the current folder. `--base` defaults to the merge-base with the upstream branch, and to `HEAD` when
    there is none. Reaching a zone's interface is information and never changes the exit code. `tests-for` stays.
    Ruling 34 refines ruling 9: a receipt is complete or partial. Rulings 39 and 43 refine ruling 27: an uncertain
    test runs unless ruling 39 spares it. "A receipt holds, pass or fail" on the design page means a stored result.
67. **Every refusal names its fix, and every verb explains itself.** Each verb answers `--help`; `cjin --help` lists
    every verb and option. The no-tests refusal (ruling 45) also offers "remove the declaration line if this file
    is a helper". A `jin.toml` in Jin 1's form is refused with the steps to move it. A test root `init` accepts is
    one `prove` accepts.
68. **Output says only what is known and only about this run.** A count not yet known is printed as "not yet
    known", never as 0. Feedback about costly tests names only tests selected in this run.
69. **What a test is built from and what it was seen to read are kept apart** in the store and in every rule:
    build inputs decide what a result covers; observed reads only add run-time files (rulings 39 and 57).
