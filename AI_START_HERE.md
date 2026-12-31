# Using Jin as a coding agent

Run `cjin prove --level <word>` where you would have run the tests. Jin runs the tests your change needs, answers
the rest from receipts, and exits with a code. Read the last lines of its output and act on them.

## When Jin helps, and when it does not

Jin helps when you have edited code or tests and want to know whether the change holds. It runs only the tests the
change reaches, at the level you ask for and below, inside the zones the change touches or the one `--zone` names.
The folder you run it from does not choose a zone.

Jin does not help:

- to find out whether code nobody has edited works. Untouched code is trusted. A test with no stored result that no
  change reaches is not run.
- to rerun a test whose stored result holds. It never does, pass or fail, and has no option to force it.
- to decide what a result blocks, who owns a zone, or what to do next across zones. That is the caller's.
- to prove anything while an installed Ting is not ready. `prove` waits for Ting within one bounded wait, then runs
  nothing and ends as the tool fault `ting-not-ready` (exit 4). Only when `ccting` is not installed at all does
  `prove` run wide: every test of the zones the change touches whose stored result does not hold, said as
  `full set, Ting not installed`. `cjin init` needs Ting and ends as a tool fault without it. In a new worktree or
  clone, run `ccting sync <checkout>` there once before its first proof.

## What not to promise

- Do not say a test "ran and passed" when Jin answered from a receipt. Say it held.
- Do not say the whole suite passed. Say which level and which zones Jin proved.
- Do not say a change is safe for the level above. When a change reaches a zone's public interface, Jin says so and
  stops; the level above has not been asked. That line never changes the exit code.
- Do not report a count Jin printed as "not yet known" as a number.
- Do not call a receipt complete when Jin said tests were left out (undeclared tests, or a test Ting could not
  place). It is partial; give the count Jin printed.
- Do not say tests ran when `--within` stopped them. They are left to run; say how many Jin said remain.
- Do not promise that a full run happened. Only `--full --because "<reason>"` makes one, and only a person asks for
  it.

## How to work with it

1. Before you start, read `jin.toml`: its `levels` list, lowest first, its `[[zone]]` tables (`name`, `paths`), its
   `[[runner]]` tables, and `outside`, `caller_env` and `[limits]` where present. `cjin --help` lists every verb and
   option; each verb answers `--help`. `cjin --version` prints the version.
2. When you add a test file, create it with `cjin new-test <path> --level <word>`, so it carries its declaration.
   An existing test file with no declaration still runs, at every level its place allows, and each run that selects
   it names it with the line to add; `cjin init --undeclared` lists each one with the line it needs. It lists only files in which a test tool lists tests, never a helper or fixture. A Rust `tests.rs` or
   `*_tests.rs` mounted with `mod` is a test file and needs the line too. Put the line on the file's first lines,
   before any code; an attribute such as `#![cfg(unix)]` is code. Adding a declaration is not a change to a test:
   committing declarations selects nothing. For tests Ting cannot place, `init --undeclared` gives the line of the
   one file the build says holds them, or says they are left out until Ting's index places them and names the
   `ccting grep` command that shows the gap; pass that to your caller.
3. After an edit, run `cjin prove --level <word>` where you would have run the tests. Use the level your caller
   asked for. Add `--zone <name>` to stay in one zone.
4. Accept "held, not run". A test answered from its receipt is as proven as one run now. Never rerun to be sure.
5. To see what would run without running it, use `cjin prove --level <word> --plan`. A plan is not a pass: it exits
   0 whatever it foresees, and tests it cannot know without building are "not yet known". To ask whether receipts
   hold with nothing run and nothing written, use `cjin proven --level <word>`.
6. If your caller gave you a time budget, pass it: `--within 150s`. Each call makes progress or says why not. Jin
   launches no test after the bound, launches the call's first file even when its earlier durations exceed the time
   left and holds back later ones that do, and stops a running test when the bound leaves it no more time; that test
   runs again on the next call. Tests that finished are saved before the call ends. On exit 5, repeat the same
   command. The tool fault `no-progress` (exit 4) means the bound left no time to make progress: say so to your
   caller and ask for a larger bound or none. After exit 1 or any other tool fault, repeating the same command on
   the same code gives the same answer: fix what it names first, or wait until Ting or the store is ready. A stopped test leaves nothing running. `--jobs <n>` runs that many test files at once.
   One test and one build have default limits unless `jin.toml`'s `[limits]` sets `test` or `build`; do not change
   them on your own.
7. Read the size line. When it says `no upstream and no develop: taken against HEAD; give --base <rev> to prove
   committed work`, committed work was not part of the change, and a zone with no receipt may not have been proven.
   Prove again with `--base <rev>` naming the commit the work started from, or tell your caller.
8. Do not change the zone map on your own. With no `jin.toml`, `cjin init` writes one with the levels, a runner table
   for each Cargo, Python or Swift project at the repository root, and the zones. It never changes a map or runner
   tables that exist; it prints the paths to add, a whole folder when all its files go to one zone. It advises a
   merge only for zones that use each other in both directions. For use in one direction it names the tests and two
   fixes: declare them at a higher level, or test through a stand-in. Pass the advice to your caller.

## Act on the last lines

| Exit | What it means | What to do |
| --- | --- | --- |
| `0` | Everything asked for holds, or the verb did what it was asked. | Report the level, the zones, and how many tests ran and held. |
| `1` | A stop: a test failed, ended in error or is disputed, a build failed, or (`proven`) a node does not hold. | Fix the code or the test. Asking again on the same code gives the same answer. |
| `4` | A tool fault: its last line is `tool fault: <reason>; slower path: <what to do instead>`. It says nothing about the code. | Report the reason and take the slower path, or pass it to your caller. Do not claim proof. |
| `5` | The work stopped before it was done: `--within` ran out, Jin was told to stop, or a file changed while a run read it. | Repeat the same command. |

Jin never exits 3. A stop outranks a tool fault, and both outrank exit 5. `--plan` exits 0 once it has said its plan.

Common tool faults and their slower paths:

- `old-config`: a `jin.toml` in Jin 1's form. Follow the steps Jin prints to move it.
- `unknown-level`: a `--level` or `new-test` level that `levels` does not list. Use a listed word.
- `usage`: an unknown verb or option, or a `--zone` that `jin.toml` does not declare. Use what `--help` prints.
- `no-runner`: a changed Rust, Python or Swift file that no runner's roots cover. Tell your caller; the fix is a
  runner root in `jin.toml`.
- `build-timeout` or `listing-timeout`: a build or listing past its limit. The fix is a longer `[limits] build`.
- `no-progress`: `--within` left no time to make progress. Ask for a larger bound or none.
- `file-exists`, `no-zone`: `new-test` created nothing. Add the declaration by hand, or pick a path in a zone.
- `not-forgettable`: `forget` on a pass or a plain failure. Prove again after the change instead.
- `ting-not-ready`: Ting was not ready, so nothing ran. Let Ting catch up (`ccting sync <checkout>`), then run the
  same command. Never report it as a pass.
- `store-not-ready`: Jin could not use its cache, so nothing ran. Follow the step the reason names, such as moving a
  store an earlier Jin wrote aside; never delete the state folder wholesale.
- `no-ting`, `listing-incomplete`: `init` could not draft the map and wrote nothing. Fix what it names and run it
  again; `init` never guesses from file names.
- `shallow-clone`: run `git fetch --unshallow`, then the same command.

A root whose build fails is a stop (exit 1) with the build's errors; Jin never reports such a root as having no test.

Jin also prints feedback that never changes the exit code: a test file with no declaration (add the line Jin prints,
above any code; if Jin names a line where the text already sits, move it above the code), a declared level not in
`levels`, a zone level on a file in no zone, a declared file in which the runner lists no test, a `jin.toml` with no
`levels`, a test written inside a product file, a test that reads a file in another zone, a slow test, skipped and
ignored tests, a tool that had to build all its targets, a program run untraced, a change that reaches a zone's
interface, how many tests Ting could not place (a gap in Ting's index, not in the repository), and
`full set, Ting not installed` for a wide run. Feedback names only tests selected in this run. Pass it on; do not
treat it as a failure.

## Errors and disputes

If you establish that the machine caused an error or a dispute, clear it with
`cjin forget <test> --because "<reason>"`, then prove again. `forget` never reopens a pass or a plain failure. Never
use it to turn a failure into a pass.

## Handing off

Say the command, the exit code, the level and zones proved, any test named as failed or disputed, any tool fault
with its reason, and whether the run was wide (`full set, Ting not installed`). See
the [README](README.md) for the first run and the [specification](docs/spec/SPEC-jin.md) for every rule.
