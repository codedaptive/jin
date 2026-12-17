# Changelog

## <version>

Jin is rebuilt on receipts kept in a tree: a receipt says the tests of one part of the repository, at one level,
passed on this code. If you used an earlier Jin, do these things differently:

- Run `cjin prove --level <word>` where you ran tests or `ccjin run`. Every run names a level.
- Install Code Chi Ting 1.0.1 or later and index the repository. Jin asks Ting what a change reaches and refuses
  when Ting cannot answer.
- Move `jin.toml` to the new form: `levels`, `[[zone]]` tables, `outside` and `[[runner]]` tables. A file in Jin 1's
  form is refused with the steps to move it; the README's "Moving from Jin 1" gives the same steps. With no
  `jin.toml`, `cjin init` writes the levels, a runner table for each Cargo, Python or Swift project at the repository
  root, and the zones. Where every file of a folder goes to one zone, it writes the folder, not its files.
- Declare each test file's level inside it, with a `codechi:test <level>` line on its first lines, before any code.
  The `level` setting on a test root is gone, and an undeclared test file is never run. `cjin init --undeclared`
  lists the line each file needs; `cjin new-test` creates new files with it. Committing the declarations selects
  nothing: adding the line is not a change to the test. For a test Ting cannot place, `init --undeclared` gives the
  line of the one file the build says holds it, or says it is left out until Ting's index places it.
- Delete the receipt files kept in the repository and the `.jin/` folder. Receipts now live in one database per
  repository per machine, under `~/.local/state/ccjin/` (`%LOCALAPPDATA%\ccjin\` on Windows).
- Make no recording run: there is none. Receipts appear where you work. A run of everything happens only when a
  person asks with `--full --because "<reason>"`.
- Bound a run yourself with `--within` and `--jobs`. The limits of 60 tests and 6 minutes per batch are gone. A
  call under `--within` makes progress or says why not: tests that finished are saved before it ends, a test the
  bound stops runs again on the next call, and a call that could make no progress exits 4. A stopped test leaves
  nothing running.
- Expect no rerun after a compiler, tool or package update. List a file outside the repository under `outside` if
  its changes should count.
- Clear an error or a dispute the machine caused with `cjin forget`. There are no flaky reruns and no `ccjin stats`.

## Jin 2.0

Prove only what changed. Jin records the inputs and outcome of each test.
It runs new tests and tests whose inputs changed. Restoring an earlier
version of a file lets Jin reuse results that match those inputs again.

Cargo and pytest record by file. Cases in one file normally run together
and share a list of inputs. Each case keeps its own result.

The command is `cjin`. It has five verbs.

- `prove` records results and runs the tests that still need an answer.
- `proven` checks the working tree or a commit without running tests.
- `tests-for` finds tests that used the current contents of a file.
- `show` explains findings, failures and gaps in the recording.
- `forget` sets aside a test's matching results for a stated reason.
