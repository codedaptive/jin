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
- in a repository Ting has not indexed, or with a Ting older than 1.0.1. Jin refuses and names the command that
  fixes it.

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

1. Before you start, read `jin.toml`: its `levels` list, lowest first, its `[[zone]]` tables (`name`, `paths`) and
   its `[[runner]]` tables. `cjin --help` lists every verb and option; each verb answers `--help`.
2. When you add a test file, create it with `cjin new-test <path> --level <word>`, so it carries its declaration.
   An existing test file with no declaration is never run; `cjin init --undeclared` lists each one with the line it
   needs. It lists only files in which a test tool lists tests, never a helper or fixture. A Rust `tests.rs` or
   `*_tests.rs` mounted with `mod` is a test file and needs the line too. Put the line on the file's first lines,
   before any code; an attribute such as `#![cfg(unix)]` is code. Adding a declaration is not a change to a test:
   committing declarations selects nothing. For tests Ting cannot place, `init --undeclared` gives the line of the
   one file the build says holds them, or says they are left out until Ting's index places them and names the
   `ccting grep` command that shows the gap; pass that to your caller.
3. After an edit, run `cjin prove --level <word>` where you would have run the tests. Use the level your caller
   asked for. Add `--zone <name>` to stay in one zone.
4. Accept "held, not run". A test answered from its receipt is as proven as one run now. Never rerun to be sure.
5. To see what would run without running it, use `cjin prove --level <word> --plan`. To ask whether receipts hold
   with nothing run and nothing written, use `cjin proven --level <word>`.
6. If your caller gave you a time budget, pass it: `--within 150s`. Each call makes progress or says why not. Jin
   launches no test after the bound, launches the call's first file even when its earlier durations exceed the time
   left and holds back later ones that do, and stops a running test when the bound leaves it no more time; that test
   runs again on the next call. Tests that finished are saved before the call ends. On exit 5, repeat the same
   command. Exit 4 under `--within` means the bound left no time to make progress: say so to your caller and ask for
   a larger bound or none. A stopped test leaves nothing running. `--jobs <n>` runs that many test files at once; the
   default is 1.
7. Do not change the zone map on your own. With no `jin.toml`, `cjin init` writes one with the levels, a runner table
   for each Cargo, Python or Swift project at the repository root, and the zones. It never changes a map or runner
   tables that exist; it prints the paths to add, a whole folder when all its files go to one zone. It advises a
   merge only for zones that use each other in both directions. For use in one direction it names the tests and two
   fixes: declare them at a higher level, or test through a stand-in. Pass the advice to your caller.

## Act on the last lines

| Exit | What it means | What to do |
| --- | --- | --- |
| `0` | Everything asked for holds. | Report the level, the zones, and how many tests ran and held. |
| `1` | A test failed, ended in error or is disputed. | Fix the code or the test. Asking again on the same code gives the same answer. |
| `3` | Refused. | Do what the last lines say, then run the same command. |
| `4` | Jin could not run or could not read what it needs, or `--within` left no time to make progress. | Report the cause it prints. Do not claim proof. |
| `5` | `--within` ran out. | Repeat the same command. |

Common refusals and their fixes:

- A test file with no declaration: add the line Jin prints, above any code. If Jin names a line where the text
  already sits, move it above the code.
- A declared level not in `levels`: use one of the listed words.
- A test that declares a zone level but sits in no zone: add its path to a zone in `jin.toml`, or declare a higher
  level.
- A declared test file in which the runner finds no test: wire it into the build, make the collector find it, stop
  ignoring its tests, or remove the declaration line if the file is a helper.
- A `jin.toml` with no `levels`: add the line Jin prints, `levels = ["zut", "zit", "rit"]`.
- A `jin.toml` in Jin 1's form: follow the steps Jin prints to move it.
- `init` says a test tool's listing is incomplete: fix that listing; `init` never guesses from file names. A refused
  `init` writes nothing, so run it again once the cause is fixed.
- A root whose tests cannot be listed (its build fails, its tool is missing): fix what Jin names. Jin never reports
  such a root as having no test.
- Ting cannot answer, or says its index is incomplete: run the Ting command Jin prints.

Jin also prints feedback that never changes the exit code: a test written inside a product file, a test that reads a
file in another zone, a slow test, a tool that had to build all its targets, a change that reaches a zone's interface,
how many tests Ting could not place (a gap in Ting's index, not in the repository). Feedback names only tests selected
in this run. Pass it on; do not treat it as a failure.

## Errors and disputes

If you establish that the machine caused an error or a dispute, clear it with
`cjin forget <test> --because "<reason>"`, then prove again. `forget` never reopens a pass or a plain failure. Never
use it to turn a failure into a pass.

## Handing off

Say the command, the exit code, the level and zones proved, and any test named as failed, refused or disputed. See
the [README](README.md) for the first run and the [specification](docs/spec/SPEC-jin.md) for every rule.
